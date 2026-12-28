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
- Every scan passes `--custom-languages ignore` right after `scan` — `the_command_scans_with_the_rule_file_in_stream_json_from_the_folder`, `narrowing_lists_only_the_named_files_of_the_rule_language`, `resolve_scan_passes_custom_languages_ignore`, `output_that_is_not_an_answer_fails_with_its_exit_code_after_a_run_of_the_filled_yaml`.
- Supplied paths narrow the scan after its options — `the_command_is_narrowed_to_the_paths_given`.
- The scan passes no config and leaves the process settings alone — `the_command_sets_nothing_else_and_passes_no_config`.
- The reader converts match lines to hits with one-based positions — `the_reader_reads_match_lines_whatever_the_check`.
- The version probe passes `--custom-languages ignore` before `--version` and reads the version from its output — `the_version_is_read_from_ast_grep_version_with_custom_languages_ignored`.

## ast_grep_files

- A path with any dot-named part is left out — `ast_grep_files_cases`.
- A whole run lists every other tracked or untracked file as an operand, whatever its language, leaving the choice by language to ast-grep — `ast_grep_files_cases`.
- A narrowed run lists only the files of the rule's language under the paths given — `ast_grep_files_cases`.
- A whole run with no listed file of the rule's language (only dot-named files among them) gives NoFiles with "no file its engine checks", never an empty list — `ast_grep_files_cases`.
- A narrowed run with no listed file of the rule's language under the paths given (none in the folder, only dot-named ones, or only ones elsewhere) gives NoFiles with `NO_FILE_UNDER_PATHS_WHY`, never "no file its engine checks" or an empty list — `ast_grep_files_cases`.
- A folder outside git fails the rule, as the other engines given listed files do — `ast_grep_files_cases`.
- A tracked submodule's path and an untracked nested repository's entry are not operands; git's listing names neither one's files — `ast_grep_files_cases`.

## RuleExtensions

- Known languages keep their own extensions and reject unrelated ones — `rule_extensions_keeps_cases`.
- Quoted names, mixed case and aliases select the same language — `rule_extensions_keeps_cases`, `rule_extensions_of_cases`.
- A missing or differently cased extension fails a known language — `rule_extensions_keeps_cases`.
- Any matching document keeps the path: the set is the union of the documents' extensions, each once — `rule_extensions_keeps_cases`, `rule_extensions_of_cases`.
- Blank and comment-only documents do not widen a rule — `rule_extensions_keeps_cases`, `rule_extensions_of_cases`.
- A marker can carry a comment but not a key suffix — `rule_extensions_keeps_cases`, `rule_extensions_of_cases`.
- No rule documents keep every path — `rule_extensions_keeps_cases`, `rule_extensions_of_cases`.
- An unknown, missing, nested-only or non-scalar language keeps every path — `rule_extensions_keeps_cases`, `rule_extensions_of_cases`.
- An unreadable document keeps every path — `rule_extensions_keeps_cases`, `rule_extensions_of_cases`.
- The set is worked out once per call from the filled rule YAML, before any file is checked — `rule_extensions_of_cases`.

## rule_extensions_at

- A rule's extensions from its YAML; any failure keeps every file — `rule_extensions_at_cases`.

## has_dot_name

- A path with any dot-named part — `has_dot_name_cases`.

## ast_grep_listed

- An sgconfig the run refuses gives no prediction, so the run's refusal stands — `ast_grep_listed_cases`.
- Resolve mode lists its files through `ast_grep_source_files`, the listing it shares with `ast_grep_files` (dot-named paths left out, no language or no-script filter), and gives no prediction — `ast_grep_listed_cases`.
- Unreadable YAML or a failed parameter fill gives no prediction — `ast_grep_listed_cases`.
- Embedded or filled repository YAML gives the no-file outcome of `ast_grep_files` only when no listed file qualifies — `ast_grep_listed_cases`.
- The paths given reach `ast_grep_files`, so a narrowed check with no file of the rule's language gives `NO_FILE_UNDER_PATHS_WHY` — `ast_grep_listed_cases`.

## ast_grep_parse_error

- The error names ast-grep and its exit code and prefers stderr — `the_error_names_the_exit_and_quotes_stderr`.
- A missing exit code appears as None — `output_that_is_not_an_answer_is_an_error`.
- Empty stderr falls back to stdout — `a_line_that_is_not_json_is_a_parse_error_quoting_stdout`.
- The quote stops at 200 bytes — `the_quote_is_cut_at_two_hundred_bytes`.

## ast_grep_reads

- The sgconfig ast-grep reads, the one the refusal reads (`nearest_sgconfig`), is listed, even above the repository — `ast_grep_reads_cases`.
- In one directory sgconfig.yml wins over sgconfig.yaml — `ast_grep_reads_cases`.
- A readable resolve file relative to the folder follows any engine config — `ast_grep_reads_cases`.
- Missing files and non-string resolve values add no paths — `ast_grep_reads_cases`.
- A config the engine would read that is there but unreadable fails the reads list — `ast_grep_reads_cases`.
- An unreadable resolve file two or more folders deep names the file in its why with one separator per OS — `ast_grep_reads_resolve_nested_unreadable`.

## count_ast_grep

- Without a base the rule is unavailable and nothing runs — `count_mode_without_a_base_is_not_available_and_nothing_runs`.
- Failure to write the filled rule stops the scan — `ast_grep_modes_report_rule_write_and_change_failures`.
- An absent engine leaves no temporary copy — `ast_grep_absent_in_count_mode_is_not_available_and_the_copy_is_gone`.
- Bad output preserves the exit code and stderr and leaves no copy — `output_that_is_not_an_answer_fails_with_its_exit_code_after_a_run_of_the_filled_yaml`.
- Failure to read the change stops the rule — `ast_grep_modes_report_rule_write_and_change_failures`.
- The count runs over the listed files, so a tracked file a .gitignore matches is counted — `base_reports_a_tracked_gitignored_heavy_test_file`.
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
- A boolean or null cannot fill a placeholder — `boolean_and_null_params_are_bad`.
- An empty or whitespace-only placeholder with no matching key reports the empty name as unknown — `a_name_not_in_params_is_unknown`.

## glob_capture

- Missing or repeated name markers give no capture — `glob_capture_cases`.
- The whole path must match and punctuation is literal — `glob_capture_cases`.
- The capture takes one nonempty part without slashes — `glob_capture_cases`.
- A star takes zero or more non-slash characters — `glob_capture_cases`.
- A question mark takes exactly one non-slash character — `glob_capture_cases`.
- A double star before another part takes zero or more directories — `glob_capture_cases`.
- A final double star accepts an empty or nested suffix after the slash — `glob_capture_cases`.

## hits_ast_grep

- Narrowed paths run in batches and hits come back in batch order — `hits_ast_grep_keeps_scan_batch_order`.
- An sgconfig declaring customLanguages in the rule folder (.yml or .yaml) or a folder above the repository is Failed by name before the rule YAML is read and nothing runs, on the plain, resolve and count paths — `sgconfig_refusals_precede_rule_reads_and_spawns`.
- An sgconfig that cannot be read (a link, non-UTF-8, an unreadable folder) or does not parse is Failed before anything runs — `sgconfig_refusals_precede_rule_reads_and_spawns`, `repository_yaml_open_errors`.
- A nearer clean sgconfig, or sgconfig.yml beside a declaring sgconfig.yaml, lets the scan run — `clean_nearest_sgconfig_allows_scan`.
- Every ast-grep rule of a rule file whose sgconfig declares customLanguages is Failed with the same why — `custom_languages_refuses_all_rules_with_the_same_reason`.
- A real ast-grep scan with a clean sgconfig still reports its finding — `clean_sgconfig_allows_ast_grep_finding`.
- Without embedded text the repository rule is filled — `no_embedded_text_runs_the_repository_file`.
- Embedded text works alone and overrides a repository copy — `embedded_text_reaches_ast_grep_through_a_temporary_file_with_no_repository_file`, `embedded_text_beats_a_repository_file_of_the_same_name`.
- Embedded placeholders receive the rule params — `params_are_filled_into_the_embedded_text`.
- An unreadable rule stops before launch — `a_rule_yaml_that_cannot_be_read_is_failed_and_nothing_runs`.
- A parent escape is outside and a symlink check meets a link; both fail, the first naming ast_grep_rule_outside_folder and the second ast_grep_rule_through_links — `refuses_parent_check_outside_folder`, `refuses_symlink_check_outside_folder` (Unix only: it makes a file symbolic link, which Windows makes only in Developer Mode or with admin rights).
- A second hard link anywhere prevents launch — `hard_link_to_outside_yaml_is_refused_without_running`, `hard_link_with_both_names_inside_is_refused_without_running`.
- A second hard link or a FIFO makes the rule YAML read fail before launch — `repository_yaml_open_errors`.
- A folder that cannot be opened during the rule read is named in the failure before launch — `repository_yaml_open_errors`.
- A link (leading out or not) or an absolute check fails before launch — `repository_yaml_open_errors`.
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
- Narrowing scans only the listed files of the rule language that are named or under a named folder — `narrowing_lists_only_the_named_files_of_the_rule_language`, `ast_grep_narrow`, `the_scan_is_narrowed_to_the_paths_given`.
- A tracked file a .gitignore matches is scanned in a whole run and in a folder run — `ast_grep_whole_run_scans_a_tracked_gitignored_file`, `ast_grep_folder_run_scans_a_tracked_gitignored_file`.
- A repository's own rule narrowed to paths with no file of its language gives no findings and the flag `NO_FILE_UNDER_PATHS_WHY`, so it is not applicable rather than covering nothing — `a_narrowed_own_ast_grep_rule_with_no_file_of_its_language_is_not_applicable`.
- Findings survive removal of the filled copy — `findings_come_through_from_a_filled_copy_that_is_gone_after`, `the_temporary_file_is_gone_after_findings`.
- A missing engine leaves no copy — `ast_grep_not_found_is_not_available_and_the_copy_is_gone`, `the_temporary_file_is_gone_after_a_run_error`.
- Rejected output preserves the exit code and removes the copy — `garbage_output_is_failed_with_the_exit_code_and_the_copy_is_gone`, `the_temporary_file_is_gone_after_rejected_output`.
- A run counts both output streams with lossy decoding — `counted_ast_grep_includes_both_streams_with_lossy_utf8`.
- Rejection or a missing executable leaves no count — `counted_ast_grep_unknown_param_leaves_no_count`, `counted_ast_grep_not_found_counts_nothing`.

## is_python_identifier

- Empty words and leading digits fail — `python_identifier_cases`.
- An underscore or Unicode letter can start a name — `python_identifier_cases`.
- Letters, digits and underscores can follow but punctuation cannot — `python_identifier_cases`.

## native_code_why

- A top-level customLanguages key, in any value or quoting, is named as declaring native code — `native_code_why_cases`.
- A nested or differently cased key, a clean config or an empty text gives nothing — `native_code_why_cases`.
- A second document or a duplicate key gives the cannot-read why with the YAML error — `native_code_why_cases`.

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
- A linked folder on the walk, a symbolic link or on Windows a junction, meets a link and fails, naming ast_grep_rule_through_links. With that setting set, the YAML is opened following the link — `a_linked_folder_on_the_walk_is_refused`, `through_setting_reads_a_linked_folder_inside`, `through_setting_reads_a_windows_junction`.
- Windows: a compressed rule YAML (a reparse point that is not a link) is read as the file it is — `compressed_file_is_read_through_disk`.
- A missing rule fails — `read_rule_yaml_tests::missing_file_reports_read_failure`.
- A parent escape is refused — `read_rule_yaml_tests::parent_file_outside_folder_is_refused`.
- A hard link outside the folder is refused, naming ast_grep_rule_hard_linked. With that setting set, a YAML with a second name, inside or outside the folder, is read — `hard_link_to_file_outside_folder_is_refused`, `hard_link_setting_reads_a_second_name_inside_or_outside`. With that setting set, the YAML is read through the read that refuses only a link count of 0: a YAML with one link is read, a link on the path is refused, and a YAML unlinked while it is opened fails with `changed while it was opened` and names no setting — `read_rule_yaml_under_hard_link_setting`.
- A resolved rule file that cannot be opened fails with its name and the read error — `a_resolved_rule_file_can_fail_at_open`.
- A refusal from the rule read (the single-link read, or the still-linked read under ast_grep_rule_hard_linked) (a link, a change while open, a second hard link, an unreadable folder, a non-file) fails the rule with its reason and returns no text — `a_resolved_rule_file_can_fail_at_open`.
- An unreadable folder above the rule fails — `hits_ast_grep_tests::repository_yaml_open_errors`.
- Non-UTF-8 contents fail — `hits_ast_grep_tests::repository_yaml_open_errors`.
- A folder alias or a parent step in the folder path still reads the rule from the canonical folder — `read_rule_yaml_reads_through_the_canonical_folder`.
- Windows: with ast_grep_rule_outside_folder set, an absolute drive path is read — `outside_setting_reads_an_absolute_drive_path`.

## ast_grep_source_files

- Lists through the command's one folder listing and leaves out dot-named paths after the read; the walk is held on the command's memo by folder, so a second call on the same memo asks git nothing, the repo top included, and lstats no path again; a failed walk is remembered as the same failure — `ast_grep_source_files_cases`, `asked_once_asks_once_per_top`.

## resolve_ast_grep

- Declared paths run in batches and named matches come back in batch order — `resolve_ast_grep_keeps_declaration_batch_order`.
- A declared path with a dot-named part is left out; resolve lists through `ast_grep_source_files`, the listing `ast_grep_files` uses — `resolve_ast_grep_cases`, `declared_resolutions_report_duplicate_names_and_extra_module_functions`.
- A missing config gives no files — `resolve_checks_the_config_and_file_list_before_scanning`.
- An unreadable config fails with its name — `resolve_checks_the_config_and_file_list_before_scanning`.
- A resolve config reached through a linked folder meets a link and fails with its name, naming ast_grep_rule_through_links. It takes the rule file's settings, so with ast_grep_rule_through_links set it is read — `a_resolve_config_through_a_linked_folder_is_refused`.
- Invalid config structure stops resolution — `resolve_checks_the_config_and_file_list_before_scanning`.
- File enumeration failure stops resolution — `resolve_checks_the_config_and_file_list_before_scanning`.
- Only in-scope declarations reach the scan — `resolve_scans_only_scoped_declarations_and_propagates_scan_errors`.
- No declared paths skip the scan — `resolve_checks_the_config_and_file_list_before_scanning`.
- Invalid entries report on the config without a line — `resolve_checks_the_config_and_file_list_before_scanning`.
- Extra functions in ignored tracked declarations produce findings; a declaration under a dot-named folder is left out and produces none — `declared_resolutions_report_duplicate_names_and_extra_module_functions`.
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
- A parent step is folded by names first, so it can resolve inside and a link it removes is not met — `subdirectory_parent_component_can_resolve_inside_folder`, `rule_yaml_path_cases`.
- A check that ends in a separator names a folder and fails as not a regular file — `rule_yaml_path_cases`, `repository_yaml_open_errors`.
- A parent escape fails, naming ast_grep_rule_outside_folder, unless that setting is set — `rule_yaml_path_tests::parent_file_outside_folder_is_refused`, `rule_yaml_path_cases`.
- A file symlink inside the folder meets a link and fails, naming ast_grep_rule_through_links. With that setting set the link is followed; what it reaches outside the folder still fails with the outside why unless ast_grep_rule_outside_folder is set too — `symlink_to_file_inside_folder_is_refused`, `through_setting_reads_a_symlinked_yaml_inside` (Unix only: a file symbolic link, which Windows makes only in Developer Mode or with admin rights).
- An outside symlink meets a link and fails, naming ast_grep_rule_through_links. With that setting set the link is followed; what it reaches outside the folder still fails with the outside why unless ast_grep_rule_outside_folder is set too — `symlink_to_file_outside_folder_is_refused` (Unix only, same reason).
- A missing file gives a read error — `rule_yaml_path_tests::missing_file_reports_read_failure`.
- A missing folder gives a read error — `a_check_under_a_missing_folder_cannot_be_read`.
- A symlinked subfolder leading outside meets a link and fails, naming ast_grep_rule_through_links. With that setting set the link is followed; what it reaches outside the folder still fails with the outside why unless ast_grep_rule_outside_folder is set too — `symlinked_subfolder_to_outside_is_refused` (Unix only, same reason).
- A linked folder inside the rule file's folder, a symbolic link or on Windows a junction, meets a link and fails, naming ast_grep_rule_through_links, unless that setting is set — `linked_folder_inside_is_refused`, `rule_yaml_path_cases`.
- A folder alias or a parent step in the rule file's folder path gives the same canonical rule path; a link in the check fails — `rule_yaml_path_cases`.
- With ast_grep_rule_outside_folder set, a climbing or absolute check is read where it points, walked from the YAML's own folder made canonical, so a link in the climbed part is followed once — `rule_yaml_path_cases`, `outside_setting_reads_parent_and_climb_back_paths`, `outside_setting_follows_a_link_in_the_climbed_part`.
- A check that climbs out and, resolved as text, comes back inside the folder is read as a path inside: with only ast_grep_rule_outside_folder set, a link on its walk fails naming ast_grep_rule_through_links, and with no link it is read — `rule_yaml_path_cases`, `outside_setting_reads_parent_and_climb_back_paths`, `climb_back_still_refuses_a_link_without_the_through_setting`.
- With only ast_grep_rule_through_links set, a link that leads outside fails with the outside why; with ast_grep_rule_outside_folder too it is read — `rule_yaml_path_cases`, `through_setting_needs_outside_setting_for_a_link_outside`.

## rule_yaml_text

- Embedded text wins over a repository file of the same name — `rule_yaml_text_cases`.
- Without embedded text the repository file is read — `rule_yaml_text_cases`.
- A missing repository file is the read error — `rule_yaml_text_cases`.

## rule_yaml_why

- Outside means outside the rule file's folder and ends (override: ast_grep_rule_outside_folder) — `rule_yaml_why_cases`.
- A link, a change while open or a part that is not a folder gives `changed while it was opened`. These never carry a setting — `rule_yaml_why_cases`.
- More than one hard link is refused and ends (override: ast_grep_rule_hard_linked) — `rule_yaml_why_cases`.
- A file that is not a regular file is named — `rule_yaml_why_cases`.
- Any other read failure gives `cannot read` with the port's reason — `rule_yaml_why_cases`.

## setup_heavier_hits

- Only added files with more setup than tests report at the first added line — `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.
- Ties and test-heavy files give no hit — `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.
- Empty files and roots without tests give no hit — `count_edges_without_tests_are_not_hits`, `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.
- Shared setup paths are exempt — `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.
- Outside matches are skipped and inside paths are relative to the folder — `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.
- Hits appear in path order with both counts and no column — `files_the_change_adds_to_with_more_setup_than_tests_are_hits`.

## sgconfig_refusal

- No sgconfig, or one without customLanguages, is no refusal — `sgconfig_refusal_cases`.
- An sgconfig declaring customLanguages is Failed, naming the file in its plain form — `sgconfig_refusal_cases`, `custom_languages_refuses_all_rules_with_the_same_reason`.
- A link, an unreadable folder or non-UTF-8 text is Failed as cannot read, naming the file — `sgconfig_refusal_cases`, `a_linked_sgconfig_is_refused`.
- A case-folded SGCONFIG.YML is refused where the file system folds case, and the rule runs where it does not — `a_case_folded_sgconfig_is_found_where_the_file_system_folds_case`.

## nearest_sgconfig

- No sgconfig in the folder or above it is none — `nearest_sgconfig_cases`.
- The nearest folder wins, sgconfig.yml before sgconfig.yaml, up to the root above the repository — `nearest_sgconfig_cases`.
- A link or an entry under an unreadable folder counts as present — `nearest_sgconfig_cases`.
- The walk starts at the resolved folder, as ast-grep's working folder does — `nearest_sgconfig_cases`.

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

## absent_skipped

- Each skip-worktree or missing path under the paths and in the rule's scope that the engine's path test keeps gives one entry with the why for its state, in index order; a checked-out path, one outside the paths or scope, and a whole run give none — `absent_skipped_cases`.

## absent_keep

- ShellCheck keeps only shell extensions and never an extensionless path; ast-grep keeps its rule's extensions outside dot-named parts; every other engine keeps what its narrowed listing keeps — `absent_keep_cases`.

## absent_in_folder

- The tracked entries not checked out, relative to the folder, in index order with their state — `absent_in_folder_keeps_relative_paths_in_index_order`.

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
- An engine without an adapter is unavailable — `every_engine_with_tested_lines_is_available`.

## availability_with

- An absent program or adapter skips the probe — `availability_with_rows`.
- A tested version needs one probe — `availability_with_rows`.
- Older or newer versions without a known limitation remain available — `availability_and_a_check_agree_on_runnable_versions`.
- A failed or empty probe alone does not prevent a run — `availability_with_rows`.
- A version missing a required feature blocks both availability and the check — `availability_and_a_check_agree_on_missing_json1`.
- Missing programs return unavailable without probing — `a_missing_program_prevents_the_rule_version_probe`
- An insufficient version identifies the missing rule capability — `rule_availability_and_check_agree`
- A sufficient version allows the rule — `rule_availability_and_check_agree`
- A git `line_refs` rule is unavailable without ripgrep — `line_refs_availability_requires_ripgrep`.
- A git `line_refs` rule is unavailable when ripgrep lacks `--json` — `line_refs_availability_requires_ripgrep`.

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
- The caller's sink is the last parameter; a failed cleanup of the base copy goes to it — `failed_base_copy_cleanup_writes_to_the_supplied_sink`.
- A missing rule folder written with '/' two folders deep is named with one separator per OS — `base_checked_nested_missing`.

## BaseCopyGuard::new

- The guard starts with no owned folder and no links and writes to the sink it is given — `guard_writes_a_failed_cleanup_as_one_line`, `a_failed_link_removal_still_removes_the_copy`.

## BaseCopyGuard::drop

- An unarmed guard leaves the folder alone — `base_copy_guard_removes_the_copy_and_never_follows_a_link`.
- Return and unwind remove the owned copy without following links — `base_copy_guard_removes_the_copy_and_never_follows_a_link`.
- Inaccessible copy metadata skips cleanup — `a_missing_copy_leaves_the_registered_link_alone`.
- A failed cleanup writes one line to the guard's sink — `guard_writes_a_failed_cleanup_as_one_line`.
- The guard ignores a failed write to its sink — `guard_ignores_a_refused_write_of_a_failed_cleanup`.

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
- Untracked paths come from the command's untracked half of the listing memo, so another change or listing on the same memo asks git nothing more — `one_untracked_listing_per_base_command`.
- An unreadable untracked file in scope fails the change and names the file in full, with the platform's separators — `change_of_names_an_unreadable_nested_untracked_file_raw`.

## check_host

- The callback receives fresh counters, no restriction and the supplied base; lookup and execution use the supplied processes and search path — `check_host_uses_supplied_processes_and_environment`.
- Production lookup and execution use the installed programs — `shellcheck_entry_reports_sc2086_finding_and_missing_program`.

## arg_units

- Ordinary text counts in UTF-16 units, so an accented letter counts once and a surrogate pair twice — `argument_units_follow_windows_quoting`.
- Empty arguments and arguments containing a space or tab count both surrounding quotes — `argument_units_follow_windows_quoting`.
- An embedded quote counts its escape and doubles the backslashes immediately before it — `argument_units_follow_windows_quoting`.
- Trailing backslashes double only before a closing quote — `argument_units_follow_windows_quoting`.

## command_line_units

- The program always counts both quotes, even with no arguments — `command_line_counts_quoted_program_and_each_argument`.
- Each argument adds a separating space and its length with Windows quoting — `command_line_counts_quoted_program_and_each_argument`.

## command_line_fits

- Exactly 32,767 UTF-16 units including the terminating NUL fit; one more does not — `command_line_limit_includes_the_terminating_nul`.

## path_batches

- No paths give no batches — `batches_preserve_order_and_respect_the_base_and_limit`.
- Whole paths stay in order and an exact fit after the program and fixed arguments stays in the batch — `batches_preserve_order_and_respect_the_base_and_limit`.
- A path that would put the command over the limit starts another batch — `batches_preserve_order_and_respect_the_base_and_limit`.
- A path too long to fit by itself stands alone — `batches_preserve_order_and_respect_the_base_and_limit`.

## with_paths

- An empty batch leaves the command unchanged — `with_paths_appends_the_batch_after_the_args`.
- Paths follow the existing arguments in batch order without changing the program, working directory or environment — `with_paths_appends_the_batch_after_the_args`.

## check_batched

- An empty batch sizes the command before the numbered batches run in order — `batches_run_in_order_sum_counts_and_stop_on_failure`.
- No paths still give one run — `batches_run_in_order_sum_counts_and_stop_on_failure`.
- `read` receives each batch's paths alongside its output — `batches_run_in_order_sum_counts_and_stop_on_failure`.
- Results come back in batch order with one character count summed over the runs — `batches_run_in_order_sum_counts_and_stop_on_failure`.
- A read failure counts the failed answer and stops later batches — `batches_run_in_order_sum_counts_and_stop_on_failure`.
- A launch failure on an oversized path leaves the count unset and stops later batches — `batches_run_in_order_sum_counts_and_stop_on_failure`.

## check_run

- A single command returns unchanged output and counts answering records plus stderr — `only_answering_records_and_stderr_count_and_output_comes_back_unchanged`.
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

## clippy_conf_free

- A failed look at clippy.toml or .clippy.toml, or at the Cargo root, means Tao cannot tell: not conf-free, so the rule runs alone outside the shared pass; no refusal, since cctao reads no clippy.toml (SPEC-scripted-checks) — `clippy_conf_free_failed_looks`.
- Files detects `clippy.toml` in a package folder or an ancestor — `true_only_when_metadata_reads_and_no_package_folder_or_ancestor_holds_a_conf_file`.
- Successful metadata with an empty package list does not establish that the workspace is configuration-free — `true_only_when_metadata_reads_and_no_package_folder_or_ancestor_holds_a_conf_file`.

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
- Ripgrep has a selector that keeps every path; the remaining engines have no selector here — `engine_keep_cases`.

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

- Each engine maps to its own entry with the expected adapter name — `entry_of_maps_every_engine_to_its_named_entry`.

## env_name_eq

- Names match ignoring ASCII case when `windows` is true, and exactly otherwise — `env_name_eq_matches_by_the_platform_case_rule`.

## env_name_starts_with

- A name matches when its first bytes equal the prefix: ignoring ASCII case when `windows` is true, exactly otherwise — `env_name_starts_with_matches_the_head_by_the_platform_case_rule`.
- A name shorter than the prefix never matches — `env_name_starts_with_matches_the_head_by_the_platform_case_rule`.

## EnvVars::get

- The first value whose name matches is returned — `get_finds_the_first_value_by_name`.
- A missing name gives None — `get_finds_the_first_value_by_name`.
- Name matching ignores ASCII case on Windows only — `get_finds_the_first_value_by_name`.
- Holding only the listed names, it gives every adapter the variable it reads — `each_adapter_finds_its_variable_in_the_listed_names`.

## EnvVars::iter

- Every pair is given in stored order — `iter_gives_every_pair_in_order`.
- An empty snapshot gives nothing — `iter_gives_every_pair_in_order`.
- Holding only the listed names and prefixes, it gives hadolint its HADOLINT_ variables — `each_adapter_finds_its_variable_in_the_listed_names`.

## failed

- The supplied text becomes stderr with no exit code — `the_text_is_the_failure_with_no_exit_code`.

## files_at

- A listed regular file in the folder remains — `files_at_cases`.
- A listed path that is a folder or is missing drops out — `files_at_cases`.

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
- A rule's hits write to a cell of their own; flowed returns its entries and the outer host's cell is untouched — `flowed_gives_the_hits_and_the_count_of_the_rules_own_check_run`.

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
- A failure keeps the whole git message, including signal text and trailing newline — `git_stop_reads_each_error_as_its_stop`.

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

- A failed clippy build with nothing on cargo's stderr is a failed rule whose stderr is empty and whose errors are the build's error lines; Tao never puts its own quote of clippy's output in that stderr — `a_failed_build_is_failed_with_code_101_cargos_stderr_and_its_error_lines`.
- A failed look at Cargo.toml while choosing the root fails the rule with `unreadable_why`, never a parent root (ADR 0132) — `hits_clippy_failed_look_at_cargo_root`.
- A workspace root printed through a symlink still yields hits relative to the rule folder — `a_workspace_root_printed_through_a_symlink_still_reads_the_hits`.
- An unresolvable workspace root fails without an exit code before Clippy runs — `an_unresolvable_workspace_stops_before_clippy`.
- An unknown parameter or malformed allow list fails before any run — `a_param_other_than_allow_is_failed_with_the_reason_and_nothing_runs`, `an_allow_that_is_not_a_list_is_failed_with_the_reason_and_nothing_runs`.
- A nesting threshold outside its range or on the wrong check fails before any run — `a_max_nesting_of_0_is_failed_with_the_range_and_nothing_runs`, `a_max_nesting_on_another_check_is_failed_with_its_check_and_nothing_runs`.
- A threshold configuration write failure stops all commands — `a_config_write_failure_is_failed_with_the_reason_and_nothing_runs`.
- No Cargo manifest at or above the folder gives NoCargoProject without a run — `no_cargo_toml_at_or_above_the_folder_is_not_available_and_runs_nothing`.
- Failed help or help without lint groups stops the check before workspace discovery — `failed_help_stops_before_clippy`, `help_without_groups_stops_before_clippy`.
- Lint groups are refused after help except for warnings — `clippy_style_group_is_refused_after_help`, `warnings_is_not_rejected_as_a_group`.
- An unlisted lint gives UnknownCheck before workspace discovery — `unknown_lint_is_an_unknown_check_before_locate`.
- A listed lint runs help, workspace discovery and Clippy in order — `single_lint_runs_help_locate_then_clippy`.
- Failed workspace discovery preserves the exit code and error and skips Clippy — `a_failed_locate_project_is_failed_with_its_code_and_stderr_and_clippy_is_not_run`.
- A workspace member runs in its own folder with findings rebased from the workspace root — `a_member_crate_is_linted_alone_and_its_paths_are_read_from_the_workspace_root`.
- Only the check output counts, not help or workspace discovery — `counted_clippy_excludes_help_and_locate_and_counts_check_streams`.
- A failed build keeps Cargo's exit code and stderr, and carries its error lines in Failed.errors — `a_failed_build_is_failed_with_code_101_cargos_stderr_and_its_error_lines`.
- A Cargo.toml `[lints]` allow of the check, by lint or by group, and of `warnings` for the check `warnings`, does not hide it — `a_cargo_lints_allow_does_not_hide_the_check`.
- A `#[allow]` or `#![allow]` of a lint check in the code does not hide it — `a_source_allow_does_not_hide_the_check`.
- A lint rule whose own `allow` param names its check, as written or with `-` read as `_`, is Failed naming the param before anything runs (SPEC-engines, params.allow into clippy) — `an_allow_naming_the_rules_own_check_is_failed_with_the_reason_and_nothing_runs`, `an_allow_param_naming_the_check_is_failed`.

## holds_go

- The walk uses `Files::list` — `holds_go_cases`.
- The walk never follows a link into a folder — `holds_go_cases`.
- Names beginning with a dot or underscore are skipped for both files and folders — `holds_go_cases`.
- Only a pattern ending in `/...` searches subfolders, skipping `testdata` and `vendor` — `holds_go_cases`.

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
- A directory named `<id>.md` does not count as an advisory file — `known_advisory_cases`.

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

## listed_at

- Keeps checked-out tracked paths and drops those left out — `listed_at_cases`.
- Untracked paths in the folder are listed relative to it — `listed_at_cases`.
- Paths outside the folder drop out — `listed_at_cases`.
- A tracked listing failure stops with git's exit code and message — `listed_at_cases`.

## git_listing

- git's listing of the repository top is held in two halves, every tracked entry with its state and the untracked paths, each taken once per memo and keyed by the top. `git_listing` gives the checked-out tracked paths then the untracked ones, and later calls answer from the memo — `git_listing_asks_git_once_per_memo`, `untracked_listed_asks_git_once_per_memo`, `tracked_listed_shares_all_states_with_git_listing`.
- The untracked half read alone asks no tracked listing — `untracked_listed_asks_git_once_per_memo`.
- A tracked listing git cannot give is stored and replayed, and the untracked half is not asked. An untracked listing git cannot give is stored and replayed, with git not asked again — `git_listing_asks_git_once_per_memo`, `untracked_listed_asks_git_once_per_memo`.
- Each half's answer, a listing or a failure, is asked once per top, and another top is asked on its own — `asked_once_asks_once_per_top`.
- The no-file check and a run of an ast-grep lone rule, a shared ast-grep group, yamllint and ShellCheck on one set of ports take one tracked and one untracked listing — `one_listing_per_command`.
- A failed tracked listing fails every rule alike with git asked once — `one_listing_per_command`.
- A base run of a git test_ratio rule, a git change_adds rule, an ast-grep count rule and yamllint asks git's untracked listing once, and a base run of git rules alone asks no tracked listing — `one_untracked_listing_per_base_command`.
- A failed untracked listing on a base run fails every rule alike with git asked once — `one_untracked_listing_per_base_command`.
- The repo top is asked once per folder per memo; a failed top is remembered and replayed as the same Stop — `repo_top_asks_once_per_folder_per_memo`.
- A multi-rule command asks the repo top once, the no-file pass and the run included — `one_listing_per_command`, `run_rules_listed_lists_git_once_per_command`.

## tracked_listed

- Every tracked entry and its state, one git call per memo shared with git_listing — `tracked_listed_shares_all_states_with_git_listing`.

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
- An unsuccessful manifest dump fails with the exit code and printed diagnostic — `manifest_walk_stops_on_bad_dumps_and_missing_packages`.
- Malformed dump output fails even after a successful exit — `manifest_walk_stops_on_bad_dumps_and_missing_packages`.
- A local dependency that cannot be resolved makes Periphery unavailable and names the dependency — `manifest_walk_stops_on_bad_dumps_and_missing_packages`.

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
- Relative paths start at the folder. Folding drops `.`, removes the name before each `..` and stops at the root. With no preceding name or root, `..` stays and the path lies under no absolute head — `a_path_under_a_head_is_named_under_the_copy`
- Outside paths and prefix lookalikes have no replacement — `a_path_under_a_head_is_named_under_the_copy`
- A relative head with a leading `..` is matched only when the `..` is kept (SPEC-layers.md:73-79) — `a_relative_head_with_a_leading_parent_matches_only_the_kept_parent`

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
- An ast-grep rule with no listed file of its language gets the same no-file reason as its run: "no file its engine checks" over the whole folder, `NO_FILE_UNDER_PATHS_WHY` when paths are given — `no_file_listed_ast_grep_cases`
- A SwiftLint rule with no listed Swift file it covers gets "no file its engine checks"; with one, no reason (SPEC-engines-common, SwiftLint) — `no_file_listed_swiftlint_cases`
- No in-scope script supplies a no-files reason — `no_file_rules_listed_cases`
- A matching script, failed listing or absent folder gives no reason — `no_file_rules_listed_cases`
- An engine with a source filter reports missing matching sources — `no_file_rules_lists_the_rule_folder_without_running_engines`
- Cargo Audit reports a missing lock file — `missing_lock_precedes_missing_engine`

## no_file_match

- One matching file suffices — `paths_matching_one_file_match`
- Untracked files count — `a_rule_matching_only_an_untracked_file_is_not_flagged`
- Ignored files absent from the listing do not count — `no_file_rules_lists_the_rule_folder_without_running_engines`.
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
- A SwiftLint rule whose paths match files but no Swift file is listed with "no file its engine checks" (SPEC-engines-common, SwiftLint) — `no_file_rules_listed_swiftlint_without_a_swift_file`

## no_file_under

- Empty selection never rules out the folder — `no_file_under_cases`
- A selected file or descendant must also match the rule — `no_file_under_cases`
- Missing paths and partial component matches do not count — `no_file_under_cases`
- Ordinary engines require a file their filter keeps — `no_file_under_cases`
- A known script list limits ShellCheck candidates — `no_file_under_cases`
- Unknown scripts leave all scoped candidates eligible — `no_file_under_cases`
- Embedded and filled ast-grep languages filter the candidates — `no_file_under_cases`
- Missing folders, invalid count parameters and failed substitution leave candidates eligible — `no_file_under_cases`
- When the ast-grep rule has no embedded YAML, the language in the repository’s rule YAML file filters candidate files by extension — `no_file_under_cases`, `repository_yaml_limits_selected_files`.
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

- .dart_tool/package_config.json before a `package:` include: a failed look, or a failed read after a good look, fails the rule before the engine runs with `unreadable_why` — `options_files_package_config_failed_look`, `options_files_package_config_unreadable_after_good_look`.
- A failed look at the governing file's pubspec.yaml while choosing the root fails the rule with `unreadable_why` naming it (ADR 0132) — `options_files_pubspec_failed_look`.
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
- An include that does not resolve because nothing is there (a missing file or a dangling link) gives `NotAvailable` naming the include and the reason — `options_files_cases` (missing include, unreadable include).
- A permission error looking up `analysis_options.yaml` gives `Failed` with the unreadable why before the walk starts — `options_files_cases` (unreadable folder).
- If `resolve_dir` fails on the rule's folder after the ancestor lookup, `NotAvailable` reports `cannot list the folder` with the path and reason — `options_files_cases` (resolve top folder fails).
- If `resolve_dir` fails on a nested folder, `NotAvailable` reports `cannot list the folder` with the nested folder that failed (not its parent) and the reason — `options_files_cases` (resolve nested folder fails).
- On Unix, a folder that resolves but cannot be listed gives `NotAvailable` with `cannot list the folder` and its path — `dart_unlistable_folder`.
- A governing file under its own `pubspec.yaml` resolves package includes from that package, not the supplied fallback root — `options_files_cases`.
- Malformed include YAML gives `Failed` naming the options file and line — `options_files_cases`.
- A package config that cannot resolve the include gives `NotAvailable` naming the include, config and `dart pub get` remedy — `options_files_cases`.
- A failed look at, or unreadable, analysis_options.yaml or an include fails the rule with the unreadable why; a missing include stays not available — `options_files_unreadable_options_fail_the_rule`.
- A pipe include, or a link to one, fails the rule with the unreadable why naming the include's path and 'not a regular file' (for a link, the link's own path, not its target); a socket or device takes the same arm with no row of its own (ADR 0134) — `options_files_pipe_include_is_not_a_regular_file` (rows pipe include, link to a pipe).
- A folder include inside the top is not available, 'cannot read the analysis options file <file>: not a regular file' — `options_files_pipe_include_is_not_a_regular_file` (row folder include).
- An unreadable relative include written with '/' two folders deep names the file in the failure with one separator per OS — `options_files_nested_include_unreadable`.

## outside

- The outside-folder refusal identifies the check — `the_refusal_names_the_check`

## own_copy

- A root or nested Cargo.lock needs its own copy — `a_cargo_lock_entry_is_copied`
- Other names including near matches do not — `a_cargo_lock_entry_is_copied`

## package_cmd

- Manifests are canonicalized with `resolve_file` — `package_cmd_cases`.
- A missing Cargo program stops package selection with NotOnPath — `metadata_errors_stop_package_selection`.
- Failed metadata stops package selection with the exit code and stderr — `metadata_errors_stop_package_selection`.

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

- `root_holding` for Package.swift: a file sets the root, nothing there goes on to the parent, and any other look error fails the rule (ADR 0132) — `run_periphery_failed_look_at_package_root`.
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
- Files not in the listing (deleted, skip-worktree or ignored) and prefix lookalikes are not given to the engine; on a narrowed run a tracked one is listed under skipped instead — `paths_given_cases`, `sparse_absent_tracked_file_is_skipped_mixed_and_alone`
- Empty selections or empty known listings give no paths — `paths_given_cases`

## Pick::flag

- `Arg` gives its flag whatever the check — `pick_flag_rows`.
- `ArgBut` gives `but_flag` for the check equal to `but` and its flag for any other — `pick_flag_rows`.
- `File` and `None` give no flag — `pick_flag_rows`.

## pick_at

- The first exact selector wins including Ruff extend-select — `an_arg_pick_is_the_first_argument_joining_flag_and_check`
- Other checks and partial selectors do not match — `an_arg_pick_does_not_match_another_check_or_a_prefix_of_it`
- A helper command has no selector — `a_helper_command_has_no_pick`
- Clippy selects `--force-warn=<lint>` for a lint and `--warn=warnings` for `warnings`, even after package options — `clippy_picks_its_warn_argument`, `a_narrowed_clippy_run_keeps_its_packages_ahead_of_the_union`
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
- Within one command's memo, an engine and canonical executable reuse the first version or absence — `probes_cache_versions_and_failures_by_canonical_executable` (Unix only: it makes a symbolic link, which Windows makes only in Developer Mode or with admin rights, `tests/probed_version.rs:11`, `tests/probed_version.rs:59`)
- Each port bundle with a separate memo probes its own version, even when another bundle found none — `independent_ports_probe_their_own_versions`.
- Different resolved executables get distinct probes — `probes_cache_versions_and_failures_by_canonical_executable` (Unix only: it makes a symbolic link, which Windows makes only in Developer Mode or with admin rights, `tests/probed_version.rs:11`, `tests/probed_version.rs:59`)
- Failed lookup or canonicalization uses the unresolved path — `probed_version_keys_the_unresolved_path_when_lookup_or_canonicalization_fails`
- A failed lookup is not reused once the program resolves in the same memo — `unresolved_cargo_does_not_mask_a_later_resolved_probe`.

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

## READ_NAMES

- Every name an adapter reads through EnvVars is listed, HOME and USERPROFILE both, PATH and PATHEXT not — `each_adapter_finds_its_variable_in_the_listed_names`.

## READ_PREFIXES

- HADOLINT_ is the one listed prefix — `each_adapter_finds_its_variable_in_the_listed_names`.

## refused

- Engines without config support reject even empty config — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- An engine whose entry declares no config support refuses a rule's config, Ting included — `config_is_refused_for_exactly_the_engines_that_take_none`
- Unsupported checks fail before running — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Absolute or escaping repository YAML paths fail — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Parent steps reaching but not crossing the folder are allowed — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Embedded YAML bypasses the path restriction — `an_ast_grep_rule_carrying_its_yaml_is_not_refused_for_a_check_outside_the_folder`
- Invalid arguments and missing flow parameters fail — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Resolve conflicts and invalid count settings fail — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Thresholds must suit the selected check — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- Valid checks and parameters pass — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`
- An absolute or climbing ast-grep check is refused before reading, with the absolute-path why or the outside why, both ending (override: ast_grep_rule_outside_folder). With that setting set it is not refused; the other two settings do not lift it — `a_refused_check_or_param_is_failed_with_its_flows_stderr_and_any_other_rule_is_not_refused`.

## is_file_at

- Answers `Result<bool, FileError>`: nothing there (`config_missing`: not found, not a folder, not a file) is false; any other look error is the error — `is_file_at_cases`.
- An absent path, a folder and a dangling link are not a file — `is_file_at_cases`.
- A file, or a link to a file, is a file — `is_file_at_cases`.

## is_folder_at

- An absent path, a file and a dangling link are not a folder — `is_folder_at_cases`.
- A folder, or a link to a folder, is a folder — `is_folder_at_cases`.

## is_file_not_followed

- An absent path, a folder, a dangling link and a link to a file are not a file — `is_file_not_followed_cases`.
- A file is a file — `is_file_not_followed_cases`.

## is_folder_not_followed

- An absent path, a file, a dangling link and a link to a folder are not a folder — `is_folder_not_followed_cases`.
- A folder is a folder — `is_folder_not_followed_cases`.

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
- A failed link removal still removes the base copy and its other links, and a link's target survives; a line is written only when the copy itself cannot be removed — `a_failed_link_removal_still_removes_the_copy`, `a_failed_link_removal_still_removes_the_copy_on_disk`.
- A copy that cannot be removed reports the folder with the removal's error — `failure_names_the_copy_folder`, `a_failed_link_removal_still_removes_the_copy`.

## replayed_run

- Repeated keys reuse output — `a_key_runs_once_and_its_output_is_replayed`
- A new key runs again — `another_key_runs_again`
- The command executed may differ from the cache key — `the_command_run_is_cmd_and_it_is_stored_under_key`
- Errors are cached too — `a_failed_run_is_replayed_as_the_same_error`

## repo_top

- A nested folder resolves to its repository root — `a_nested_folder_resolves_to_its_repository_top`
- Git lookup errors stop listing — `no_file_rules_outside_a_repository_settles_nothing`
- Canonicalization failure names the top without an exit code — `an_unresolvable_top_is_named_without_an_exit_code`.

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

- An engine without an adapter is unavailable — `rule_availability_in_cases`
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
- A missing rule folder written with '/' two folders deep is named with one separator per OS — `rule_folder_or_why_nested_missing`.

## rule_host

- The rule retains lookup, optional base, path selection and skipped-file storage — `rule_host_copies_on_path_and_base_and_takes_run_and_raw_chars`
- The supplied runner and counter replace the originals — `rule_host_copies_on_path_and_base_and_takes_run_and_raw_chars`
- The given uncertain cell becomes the host's — `rule_host_copies_on_path_and_base_and_takes_run_and_raw_chars`.

## rule_reads

- Existing explicit configs count unless already checked — `only_existing_configs_outside_the_checked_set_are_listed`
- Missing or absent configs add nothing — `only_existing_configs_outside_the_checked_set_are_listed`
- Local reads are relative and outside reads retain the full path — `rule_reads_discovers_engine_configs_without_explicit_config`
- Engine discovery works without an explicit config — `rule_reads_discovers_engine_configs_without_explicit_config`
- Explicit and discovered paths are sorted, and an explicit config also reported by the engine appears only once — `explicit_and_discovered_reads_are_sorted_and_unique`.
- ShellCheck ignores implicit rc and sourced files — `rule_reads_shellcheck_ignores_local_rc_and_sourced_files`
- The config files read are the ones the engine's reader finds — `each_reader_returns_its_own_inputs`, `rule_reads_discovers_engine_configs_without_explicit_config`.
- An unreadable rule config fails the reads list — `only_existing_configs_outside_the_checked_set_are_listed`.
- An unreadable explicit config two or more folders deep names the file in its why with one separator per OS — `rule_reads_explicit_config_nested_unreadable`.

## rule_run_of

- Hits become scoped findings without a no-files flag — `hits_are_its_findings_inside_its_paths_with_no_flag`
- NoFiles gives empty findings with the reason — `no_files_is_no_findings_with_its_why_as_the_flag`
- Unavailability carries a cause — `another_stop_is_its_outcome_with_its_cause_and_no_flag`
- Missing helpers have a distinct cause — `a_program_the_engine_does_not_need_missing_is_a_helper_not_on_path`
- Failure retains status and stderr without a cause — `a_failed_stop_keeps_its_code_and_stderr`

## run_actionlint

- .github/actionlint.yaml and .yml: a failed look at it (other than nothing there, as `config_missing` says) fails the rule before the engine runs, with `unreadable_why` naming the file and the look error (ADR 0129, ADR 0111) — `run_actionlint_failed_look`.
- Workflow paths run in batches and hits come back in batch order — `run_actionlint_batches_in_order`.
- A `paths` ignore in `.github/actionlint.yaml` fails the rule and names the config — `actionlint_rule_reports_workflows_suppressions_and_availability`.
- A stopped workflow listing gives `Failed` before launch — `run_actionlint_failures`.
- No applicable workflow gives `NoFiles` — `run_actionlint_failures`.
- If the supplied paths exclude every applicable workflow, `NoFiles` names the path restriction — `run_actionlint_failures`.
- Without a named config, the repository's `.github/actionlint.yaml` governs suppression checks — `actionlint_rule_reports_workflows_suppressions_and_availability`.
- An unreadable named config gives `Failed` naming its path before launch — `run_actionlint_failures`.
- A merge key in the workflow suppression settings fails the rule — `actionlint_rule_reports_workflows_suppressions_and_availability`.
- A missing requested ShellCheck or pyflakes integration makes the rule unavailable and names the missing program — `actionlint_rule_reports_workflows_suppressions_and_availability`.
- If actionlint cannot be found at launch, `NotOnPath` names actionlint — `run_actionlint_failures`.
- A check missing from the reported kinds is unavailable and names the unknown kind — `actionlint_rule_reports_workflows_suppressions_and_availability`.
- A malformed JSON report gives `Failed` with the engine exit code — `run_actionlint_failures`.

## run_cargo_audit

- The home comes from the supplied environment, not the process's. The advisory database uses `CARGO_HOME` first, then the home variable — `run_cargo_audit_uses_the_supplied_home_and_database`, `advisory_db_cases`.
- With neither set, the result is NotAvailable — `run_cargo_audit_uses_the_supplied_home_and_database`.
- A database with no `crates` folder is NotAvailable and names the database — `run_cargo_audit_uses_the_supplied_home_and_database`.
- Otherwise the check runs with `--db <db>` — `run_cargo_audit_uses_the_supplied_home_and_database`.
- A `RUSTSEC-` id absent from the database gives `UnknownCheck` rather than a clean result — `unknown_advisory_is_not_available`.
- Invalid JSON gives `Failed` with the engine's exit code even on exit zero — `run_cargo_audit_rejects_invalid_report`.

## run_cargo_metadata

- A manifest reached through a folder path that is not canonical is compared at its real location, so the layer finding is still reported — `cargo_lower_depends_on_higher_through_a_link`.
- A path dependency the tool reports through a link is placed by the folder the link leads to, so its layer finding is reported — `cargo_dependency_through_a_link_is_placed_by_its_real_folder`, `cargo_lower_depends_on_higher`, `cargo_metadata_keeps_unresolved_package_paths`.
- Missing layers fail without an exit code and name the parameter — `cargo_metadata_failures`.
- An unresolved input manifest fails without an exit code and names the manifest — `cargo_metadata_failures`.
- A workspace member already covered by a metadata answer needs no second run — `cargo_metadata_uses_the_first_workspace_record_once`.
- An unsuccessful metadata command fails with its status and diagnostic — `cargo_metadata_failures`.
- Malformed metadata fails even after a successful exit — `cargo_metadata_failures`.
- A dependency on a higher layer gives a finding at the package manifest without a line or column — `cargo_metadata_keeps_unresolved_package_paths`.
- When a returned package manifest cannot be resolved, the finding uses the reported manifest path — `cargo_metadata_keeps_unresolved_package_paths`.
- Only the first package record for a manifest contributes dependencies — `cargo_metadata_uses_the_first_workspace_record_once`.
- When a dependency folder cannot be resolved, the finding uses the reported folder — `cargo_metadata_keeps_unresolved_package_paths`.

## run_detekt

- detekt.yml, when the rule names no config: a failed look at it (other than nothing there, as `config_missing` says) fails the rule before the engine runs, with `unreadable_why` naming the file and the look error (ADR 0129, ADR 0111) — `run_detekt_failed_look`.
- Each path batch gets its own SARIF report and hits come back in batch order — `run_detekt_batches_reports_and_counts_without_console`.
- Without a named config, `detekt.yml` in the rule folder supplies the base settings; it cannot disable or exclude the picked rule, but invalid settings for another rule fail the run — `run_detekt_config_layers`, `repo_config_cannot_switch_off_or_exclude_picked_rule`, `invalid_other_rule_in_repo_config_fails`.
- The SARIF report supplies findings for the picked rule; the raw count includes matching report text and stderr but not console output — `run_detekt_counts_the_matching_report_and_stderr_without_console`.
- A named config takes precedence over `detekt.yml` and precedes the generated layer — `run_detekt_config_layers`.
- Failure to write the config layer gives `Failed` without an exit code — `run_detekt_temp_failures`.
- Failure to create the SARIF report file gives `Failed` without an exit code — `run_detekt_temp_failures`.
- A comma in an explicit config two or more folders deep rejects the path and names it with one separator per OS — `run_detekt_nested_config_with_comma_is_rejected`.

## run_group

- One shared run answers each rule within its scope and counts once — `one_run_answers_each_rule_with_its_own_codes_and_paths_and_counts_once`
- A leading watch rule yields the count to the first non-watch rule — `watch_first_shared_run_counts_on_the_non_watch_rule`
- An all-watch group carries no count — `all_watch_shared_run_is_not_counted`
- Missing programs leave all members unavailable and uncounted — `a_run_not_found_makes_every_rule_not_available_uncounted`
- Unreadable output fails all members — `output_no_reader_can_read_fails_every_rule`
- Unknown checks settle first and remaining checks retry without them — `an_unknown_check_falls_on_its_rule_and_the_rest_run_again_without_it`
- Early stops keep their position without joining the pass — `a_rule_stopped_before_its_run_stays_out_of_it_and_the_count_goes_on_the_first_rule_run`
- Each rule in a shared run gets the uncertain entries its own hits call wrote, under its own rule id; a rule that wrote none gets none — `run_group_carries_each_rules_uncertainty`.
- Unavailable engines run nothing — `an_engine_not_available_runs_nothing`
- Base-only checks stay out when there is no base — `a_rule_marked_only_with_base_with_no_base_stays_out_of_the_shared_run`

## run_hadolint

- .hadolint.yaml and .yml: a failed look at it (other than nothing there, as `config_missing` says) fails the rule before the engine runs, with `unreadable_why` naming the file and the look error (ADR 0129, ADR 0111) — `run_hadolint_failed_look`.
- Dockerfile paths run in batches and hits come back in batch order — `run_hadolint_batches_in_order`.
- Variables come from the supplied environment, not the process's. The engine receives every variable except those whose names start with `HADOLINT_`; on Windows that prefix matches in any ASCII case (`hadolint_`, `Hadolint_`), elsewhere only as written — `run_hadolint_uses_the_supplied_variables_and_config`.
- A discovered or explicit config that lists the check under `ignored` gives Failed without running the engine — `run_hadolint_uses_the_supplied_variables_and_config`.
- No applicable Dockerfile gives `NoFiles` — `run_hadolint_stops_before_launch`.
- If the supplied paths exclude every applicable Dockerfile, `NoFiles` names the path restriction — `run_hadolint_stops_before_launch`.
- An unlisted DL or SC code is not available; an SC code also explains the optional ShellCheck checks — `unknown_dl_code`, `shellcheck_code`.
- With no repository or rule config, the check still reports a Dockerfile violation — `dockerfile`.
- Failure to write the empty config gives `Failed` without an exit code — `run_hadolint_stops_before_launch`.
- An unreadable named config gives `Failed` naming the config — `run_hadolint_stops_before_launch`.

## run_in_copy

- An absent rule folder settles without running — `absent_base_folder_settles_known_rules_before_unknown_failures`
- A failed head-entry rewrite stops every rule — `an_unreadable_compile_database_fails_every_rule`
- A sibling that cannot be listed or linked stops every rule — `an_unlistable_sibling_parent_fails_every_base_rule_and_cleans_up`
- A present folder runs against base content and selected paths — `base_copy_links_environment_runs_eslint_and_cleans_up`, `base_run_lists_only_base_files_under_the_path`
- Missing nested repositories stay unlinked — `missing_nested_repository_is_not_linked_in_the_base_copy`, `windows_missing_nested_repository_is_not_linked_in_the_base_copy`
- With git off PATH at copy setup, git rules are unavailable and other rules fail — `run_in_copy_fails_non_git_rules_when_git_is_absent_at_the_copy_step`.
- With git on PATH but version control unavailable at copy setup, both git and other rules fail — `run_in_copy_fails_non_git_rules_when_git_is_absent_at_the_copy_step`.

## run_markdownlint

- The options file and the applying .markdownlint.* configs: a failed look at it (other than nothing there, as `config_missing` says) fails the rule before the engine runs, with `unreadable_why` naming the file and the look error (ADR 0129, ADR 0111); the look error wins over config_stop's own stop — `run_markdownlint_failed_look`, `run_markdownlint_failed_look_overrides_options_file`.
- Disabling the requested rule in `.markdownlint.json` or its alias in `.markdownlint.yaml` makes the rule unavailable and names the file and setting — `markdownlint_rule_reports_findings_configs_and_availability`.
- The read-error suffix is `FileError`'s text — `markdownlint_cli2::config_stop_tests::config_stop_cases`.

## run_mypy

- Never batched; a command line past 32,767 characters fails the rule before mypy runs, naming the limit — `run_mypy_refuses_an_oversized_file_list_before_launch`.
- A module section in `mypy.ini` that sets `ignore_errors` to true fails the rule and names the setting — `config_ignore_errors_fails_the_rule`.
- A config named by the rule is checked for suppressions even under a nonstandard filename — `run_mypy_config_failures`.
- Config discovery resolves the repository top again after listing; if it cannot be resolved, only the rule folder is searched, so a `mypy.ini` above the rule folder does not govern the run — `run_mypy_config_search_stops_at_the_resolved_top`.
- When the top resolves, a `mypy.ini` at the top governs a nested rule folder — `run_mypy_config_search_stops_at_the_resolved_top`.
- An unreadable named config gives `Failed` naming the config without an exit code — `run_mypy_config_failures`.
- An unreadable candidate config fails the rule before mypy runs — `run_mypy_unreadable_config_fails_before_launch`.
- An unreadable explicit config two or more folders deep names the relative file in the failure with one separator per OS — `run_mypy_explicit_config_nested_unreadable`.

## run_pass

- Only pending selectors enter the shared command — `pending_rules_share_one_real_run_and_a_helper_runs_once`
- Helpers run once or reuse earlier answers — `pending_rules_share_one_real_run_and_a_helper_runs_once`
- Group environment overrides matching variables and distinct environments run separately — `pending_rules_share_one_real_run_and_a_helper_runs_once`
- Supplied operands replace everything after the pick when the command fits — `markdownlint_replaces_files_after_the_config`
- An oversized operand union leaves each command's own files in place — `oversized_operand_union_keeps_the_files_and_shares_across_configs`
- An oversized selector union runs each rule's own command instead of sharing — `oversized_pick_union_runs_each_rules_own_command`
- A second check batch after using the operand union reruns the pass without that union — `markdownlint_second_pick_reruns_without_operand_union`
- The batches contribute one summed character count — `batched_flow_has_one_summed_count`
- A shared Ruff selection counts both streams even with watch rules — `shared_select_counts_both_streams_even_with_watch`
- One Clippy key counts non-watch checks together and multiple keys retain separate counts — `shared_clippy_counts_non_watch_checks_only_for_one_key`
- All-watch groups produce no group charge — `all_watch_shared_run_is_not_counted`

## run_phpstan

- phpstan's phpstan.neon names: a failed look at it (other than nothing there, as `config_missing` says) fails the rule before the engine runs, with `unreadable_why` naming the file and the look error (ADR 0129, ADR 0111) — `run_phpstan_failed_look`.
- Never batched; a command line past 32,767 characters fails the rule before PHPStan runs, naming the limit — `run_phpstan_refuses_an_oversized_file_list_before_launch`.
- The run uses the repository's `phpstan.neon` but its baseline, `ignoreErrors` and `excludePaths` do not hide findings — `phpstan_rule_reports_levels_suppressions_and_availability`.
- No applicable PHP file gives `NoFiles` before config selection — `run_phpstan_wrapper_failures`.
- With no named or discovered config the rule is unavailable and names `phpstan.neon` — `phpstan_rule_reports_levels_suppressions_and_availability`.
- A percent sign in the config path gives `Failed` naming the path without an exit code — `run_phpstan_wrapper_failures`.
- Failure to write the wrapper config gives `Failed` without an exit code — `run_phpstan_wrapper_failures`.
- An unknown level makes the rule unavailable and identifies the missing level config — `phpstan_rule_reports_levels_suppressions_and_availability`.
- PHPStan reporting no files to analyse gives `NoFiles` even when PHP files were supplied — `run_phpstan_report_errors`.
- A malformed JSON report gives `Failed` with the engine exit code — `run_phpstan_report_errors`.

## run_rubocop

- An inherited `.rubocop_todo.yml` naming the selected cop fails the rule and identifies the todo file — `rubocop_rule_reports_findings_clean_todo_and_absence`.

## run_rules_at_base

- No selected rules give no probes and only distinct unknown-id failures — `no_selected_rules_leave_only_distinct_unknown_ids`
- Selected rules run with the supplied ports on the checkout — `base_copy_links_environment_runs_eslint_and_cleans_up`
- Selection follows renamed files back to their old paths — `renamed_file_is_kept_under_its_base_path_when_only_covers_its_new_path`
- Checkout failure reaches every selected rule — `base_copy_checkout_failure_and_existing_folder`
- Unknown failures follow known results — `absent_base_folder_settles_known_rules_before_unknown_failures`
- The sink is the last parameter; a failed cleanup of the base copy goes to it — `failed_base_copy_cleanup_writes_to_the_supplied_sink`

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
- On a narrowed run a tracked file under the paths that is not in the working tree is skipped once per rule that takes its path: git's skip-worktree gives "git marks it skip-worktree; no engine was given it", a missing file gives "tracked but not in the working tree; no engine was given it"; it is never given to an engine and the exit is unchanged — `sparse_absent_tracked_file_is_skipped_mixed_and_alone`
- A rule whose only file under the paths is not in the working tree stays not applicable with that skipped entry; a rule that does not take the path, a whole run and a base run add none — `sparse_absent_tracked_file_is_skipped_mixed_and_alone`

## run_rules_listed

- One listing serves a lone ast-grep rule and a shared group — `run_rules_listed_lists_git_once_per_command`.
- Markdownlint rules share one counted command and receive their own findings — `run_rules_listed_markdownlint_shares_one_counted_run`
- Scoped and unscoped Markdownlint rules share inputs but keep separate scopes — `run_rules_listed_markdownlint_shares_scoped_and_unscoped_rules`
- Refusal precedes file checks and engine lookup — `a_refused_rule_is_failed_before_the_no_file_flag_with_nothing_run_or_looked_up`, `the_central_settle_runs_before_every_flow`
- Invalid count and escaping YAML fail even without ast-grep — `a_bad_count_param_with_ast_grep_absent_is_failed_not_not_available`, `a_check_climbing_above_the_folder_with_ast_grep_absent_is_failed_not_not_available`
- A rule whose outside kit sits at `**` gets the no-match reason without running Clippy — `outside_kit_excluding_every_path_never_runs_clippy`
- A path miss settles without lookup or execution — `a_rule_matching_no_file_is_flagged_with_nothing_run_or_looked_up`
- A rule run alone gets the uncertain entries its hits wrote, which its engine has already cut to the run's given paths, and the cell is emptied before each rule — `run_rules_listed_keeps_each_lone_rules_uncertainty`; lone and grouped rules are given the same paths — `an_apart_rule_runs_alone_over_the_folder_while_the_others_get_the_paths`.
- An sgconfig declaring customLanguages fails every ast-grep rule before the no-files checks, other engines unaffected — `sgconfig_refusal_precedes_no_files_for_every_ast_grep_rule`
- A matching file allows execution — `a_rule_matching_a_file_runs_with_no_flag`
- A batched run's `files` holds every listed file across all batches — `a_rule_matching_a_file_runs_with_no_flag`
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
- Folder failure leaves empty checked files and reads for an available engine — `folder_failure_has_empty_files_and_reads`.
- Rule refusal and exclusion of all paths take precedence over a failed listing — `failed_listing_precedes_listed_no_file_availability_and_run`.
- A failed listing takes precedence over a path miss, engine availability and execution — `failed_listing_precedes_listed_no_file_availability_and_run`, `failed_listing_precedes_not_available`.
- Outside a repository an unknown listing lets Ruff proceed — `ruff_reaches_hits_outside_a_repository`.
- A failed script listing fails ShellCheck even when the engine is absent — `failed_listing_precedes_not_available`.
- Missing git makes a git rule unavailable but fails other rules that need the listing — `a_git_rule_without_git_is_not_available`.
- A broken index fails only the Clippy rules not excluded everywhere and runs no Clippy command — `clippy_rules_fail_on_listing_failure_except_excluded_rules`.
- A reads list that cannot be made fails the rule in place of its outcome: Failed with the why, no exit code, no findings, no reads list, keeping the checked files and skipped list; a rule settled before its run, not available, with no files or no folder makes no reads list — `a_run_takes_its_reads_list_or_fails_with_its_why`.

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

- A manifest reached through a folder path that is not canonical is compared at its real location, so the layer finding is still reported — `swift_lower_depends_on_higher_through_a_link`.
- A path dependency the tool reports through a link is placed by the folder the link leads to, so its layer finding is reported — `swift_dependency_through_a_link_is_placed_by_its_real_folder`, `swift_lower_depends_on_higher`, `swift_package_keeps_unresolved_dependency_paths`.
- Missing layers fail without an exit code and name the parameter — `swift_package_failures`.
- Failure to create the scratch folder fails the rule without an exit code — `swift_package_failures`.
- An unresolved input manifest fails without an exit code and names the manifest — `swift_package_failures`.
- Malformed package output fails even after a successful exit — `swift_package_failures`.
- When a dependency folder cannot be resolved, the finding uses the reported folder — `swift_package_keeps_unresolved_dependency_paths`.
- A dependency on a higher layer gives a finding at the package manifest without a line or column — `swift_package_keeps_unresolved_dependency_paths`.

## run_vale

- Prose files run in batches and hits come back in batch order — `run_vale_batches_in_order`.
- A rule config that is a link gives `vale ls-config` the resolved target path — `run_vale_resolves_probe_config_before_wrapper_failure`.
- An unavailable repository listing with git absent gives `NotOnPath` naming git — `run_vale_source_stops`.
- No applicable prose file gives `NoFiles` — `run_vale_source_stops`.
- A style absent from the repository's `BasedOnStyles` gives `NotAvailable` naming the style — `vale_rule_reports_findings_config_and_availability`.
- Failure to write the wrapper config gives `Failed` without an exit code — `run_vale_resolves_probe_config_before_wrapper_failure`.
- A check Vale does not recognize gives `UnknownCheck` — `vale_rule_reports_findings_config_and_availability`.

## run_yamllint

- The yamllint config chain: a failed look at it (other than nothing there, as `config_missing` says) fails the rule before the engine runs, with `unreadable_why` naming the file and the look error (ADR 0129, ADR 0111) — `run_yamllint_failed_look`.
- YAML paths run in batches and hits come back in batch order — `run_yamllint_batches_in_order`.
- The run extends the discovered `.yamllint` but enables the requested rule even when that file disables it and clears inherited file ignores — `run_yamllint_rejects_non_unicode_base`, `yamllint_rule_reports_findings_failures_and_availability`.
- A missing named config gives `Failed` naming its path — `yamllint_rule_reports_findings_failures_and_availability`.
- A discovered base config path that is not UTF-8 gives `Failed` naming the file without an exit code — `run_yamllint_rejects_non_unicode_base`.
- A rule yamllint does not recognize gives `UnknownCheck` naming the rule — `yamllint_rule_reports_findings_failures_and_availability`.

## runs_apart

- Pylint duplicate-code and cyclic-import run apart by code or name — `runs_apart_cases`
- Other checks and engines do not run apart — `runs_apart_cases`

## ScratchDir::new

- `new` makes a temp folder `cctao-periphery-…` — `creates_periphery_folder`.
- `new` returns the creation error when no temporary folder can be made — `scratch_creation_reports_failure`.

## ScratchDir::drop

- Drop removes the folder and everything in it — `removes_scratch_folder_and_contents`.
- Drop is quiet when the folder is already gone — `tolerates_already_removed_folder`.

## sets_dir_threshold

- A named directory threshold counts — `sets_dir_threshold_is_true_only_for_a_dir_reach_threshold_the_rule_names`
- Missing thresholds, unrelated parameters and other reaches do not — `sets_dir_threshold_is_true_only_for_a_dir_reach_threshold_the_rule_names`

## config_held

- A `.gitleaks.toml` file or folder counts as a config — `config_held_cases`.
- A `.gitleaks.toml` link to a file or folder counts as a config — `config_held_cases`.
- A dangling `.gitleaks.toml` link, an absent `.gitleaks.toml`, or a path that is a file (not a folder) does not count — `config_held_cases`.
- Any other failed look (permission denied, an I/O error) counts as a config, so the path holds its own settings (ADR 0111) — `config_held_cases`.

## settings_held

- A `.gitleaks.toml` under any supplied path counts as settings if it is a file, a folder or a link to either, or when the look at it fails for any reason other than nothing being there, but not a dangling link (ADR 0111) — `settings_held_cases`.
- A `.gitleaksignore` under any supplied path counts as settings if it is a file, a link to a file, or anything `ignore_text` refuses as `not a regular file` (a pipe here), but not when it is absent, a folder, a link to a folder or a dangling link, nor when the supplied path is itself a file — `settings_held_cases`.
- A `.gitleaksignore` under a supplied path also counts as settings when the look at it fails for any reason other than nothing being there — `settings_held_cases`.

## shared_cmd

- Ruff keeps select or extend-select spelling in command and key — `ruff_runs_with_the_union_in_place_of_its_select`
- Clippy replaces its picked argument with the union, `--force-warn=<lint>` for each lint and `--warn=warnings` for `warnings` — `clippy_runs_with_each_warn_of_the_union_where_its_own_was`, `clippy_gives_one_warn_per_check`, `clippy_picks_its_warn_argument`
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

- Only skipped paths within both scopes survive in input order — `skipped_paths_keep_input_order_within_rule_and_only`.

## source_files

- Tracked regular files survive but paths under symlinked folders do not — `source_files_excludes_files_under_a_symlinked_folder`
- Untracked sources count while ignored sources do not — `git_ignored_kotlin_is_not_checked`, `violation_is_found`
- A file outside the engine filter does not count — `no_c_file_precedes_missing_engine`
- Repository lookup failure stops listing — `source_files_stops_outside_a_repository`
- A tracked listing failure propagates — `source_files_propagates_a_tracked_listing_failure`
- An untracked listing failure propagates — `source_files_listing_errors`.

## stopped

- Generic unavailability and failure retain their kind — `not_available_and_failed_keep_their_kind`
- FailedBuild becomes Failed with its errors; every other Failed has empty errors — `not_available_and_failed_keep_their_kind`
- A missing Cargo project preserves the reason — `no_cargo_project_is_not_available_with_its_why_as_given`
- A missing program names the PATH failure — `a_program_the_engine_does_not_need_missing_is_a_helper_not_on_path`
- NoFiles becomes empty findings — `no_files_is_no_findings`
- Unknown checks identify the engine and check — `a_swiftlint_rule_swiftlint_does_not_know_is_not_available_naming_engine_and_check`, `an_unknown_check_names_the_engine_by_its_rule_file_name`
- Unknown checks use only the matching engine version — `an_unknown_check_names_its_engines_version_and_no_other_engines`, `an_engine_listed_with_no_version_is_version_unknown`
- Unlisted checks prefix the engine version to its message — `a_check_not_listed_names_its_engines_version_before_what_it_said`
- A missing version never borrows another engine's version — `a_check_not_listed_with_no_version_read_is_version_unknown`, `a_check_not_listed_never_takes_another_engines_version`

## fits_or_stop

- A command line that fits in 32,767 characters gives `Ok` — `too_long_refuses_only_commands_over_the_limit`.
- A command line over 32,767 characters fails the rule with the limit's why and no exit code — `fits_or_stop_refuses_only_commands_over_the_limit`.

## too_long

- A command line that fits in 32,767 characters gives `None` — `too_long_refuses_only_commands_over_the_limit`.
- A command line over 32,767 characters gives a `ProcError::Spawn` naming the limit — `too_long_refuses_only_commands_over_the_limit`.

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
- Clippy gives each lint `--force-warn=<lint>` and the check `warnings` `--warn=warnings` — `clippy_gives_one_warn_per_check`
- SwiftLint flags follow first occurrence order — `swiftlint_gives_one_only_rule_per_distinct_check_in_order`
- File picks and absent picks produce no flags — `a_file_pick_gives_no_arguments`, `no_pick_gives_no_arguments`

## union_operands

- Markdownlint and SwiftLint combine the arguments after the pick, sorted and distinct — `markdownlint_and_swiftlint_combine_files_after_the_pick`
- Other engines get no operand replacement — `markdownlint_and_swiftlint_combine_files_after_the_pick`

## unknown_rule_run

- Unknown ids fail on Tessera with no code, count or checked files — `an_unknown_id_is_failed_on_tessera`

## unrun

- Each rule gets the supplied outcome without checked files or counts — `each_rule_carries_its_outcome_and_each_engine_is_listed_once`
- Each engine appears once without a version — `each_rule_carries_its_outcome_and_each_engine_is_listed_once`

## version_in

- Engines without adapters have no version — `an_engine_without_an_adapter_has_no_version`
- The supplied host probes an available engine for its version or none on failure — `probes_cache_versions_and_failures_by_canonical_executable` (Unix only: it makes a symbolic link, which Windows makes only in Developer Mode or with admin rights, `tests/probed_version.rs:11`, `tests/probed_version.rs:59`)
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
- Missing destination parents are created — `write_compile_database_cases`
- Parent creation failure propagates — `flags_are_rebased_and_io_errors_leave_existing_files_intact`
- An existing destination is never overwritten — `flags_are_rebased_and_io_errors_leave_existing_files_intact`
- A write refused at a destination link propagates without changing its target — `write_compile_database_cases`

## RuleRun::new

- A counted run keeps the rule, engine, outcome and count — `new_with_a_count_gives_its_fields`.
- Zero characters differs from an unknown count — `rule_runs_compare_by_every_field`.
- A failed run without a count keeps its failure and no count — `new_with_no_count_gives_its_fields`.
- An empty run starts without a reason, cause, file list, read list, skips or uncertain entries — `new_has_no_no_files_flag_even_for_an_empty_run_with_no_count`.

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

## RuleRun::with_uncertain

- Entries replace earlier entries in input order without changing other fields; repeated entries stay repeated; an empty list clears earlier entries — `with_uncertain_keeps_the_given_order_and_all_other_fields`.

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
- An argument check joins its flag after the fixed arguments and before parameters, config and trailing arguments — `an_arg_pick_joins_the_check_to_its_flag_between_the_fixed_args_then_params_config_and_after`.
- A check beginning with a dash stays attached to the flag — `a_check_beginning_with_a_dash_stays_one_argument_with_its_flag`.
- A file check passes the option and path separately — `a_file_pick_passes_the_option_then_the_path_as_two_arguments`.
- An entry without a check option omits the check — `a_none_pick_passes_no_check`.
- Missing configuration or a missing configuration option adds no config argument — `no_config_given_adds_no_config_argument`, `an_entry_without_a_config_flag_drops_the_rules_config`.

## shell_files

- Shell files come from checked-out and untracked regular paths with a readable shell head — `shell_files_cases`, `checked_out_scripts_require_a_readable_head`.
- Scripts come from the command's one listing under git's own names, so a Unix name holding a backslash is kept — `shell_files_keeps_git_names`.
- Two calls on one memo list once — `shell_files_reads_the_folder_listing_once`.

## ignored_python

- Ignored folders require a Python file below them and links are not traversed — `ignored_python_cases`.
- Outside a repository the ignored list is empty — `ignored_python_repository_errors`.
- If listing ignored paths is unavailable and git is absent, `NotOnPath` names git — `ignored_python_repository_errors`.
- An individually ignored Python file is retained as a file without a folder walk — `ignored_python_cases`.
- An unreadable ignored folder is omitted even if it contains Python files — `ignored_python_cases`.

## text_line_count

- A zero byte in the first 8000 bytes means binary; otherwise count lines including an unterminated last line — `text_line_count_cases`.

## co_change_of

- Untracked nonempty text starts on line one; empty and binary files have no first line — `co_change_of_cases`.
- Failure to find the repository top stops the listing with the git error — `co_change_repository_errors`.
- Failure to resolve the base preserves the git status and message — `co_change_repository_errors`.
- An unknown revision fails without an exit code and names the base — `co_change_repository_errors`.
- Failure to list changes preserves the git status and message — `co_change_repository_errors`.
- No tracked changes still allows untracked paths — `co_change_of_cases`.
- A missing patch fails without an exit code and names the base — `co_change_repository_errors`.
- A malformed patch fails without an exit code and names the base — `co_change_repository_errors`.
- Untracked paths come from the command's untracked half of the listing memo, so another change or listing on the same memo asks git nothing more — `one_untracked_listing_per_base_command`.
- Failure to list untracked paths preserves the git status and message — `co_change_repository_errors`.
- A tracked file with several additions gets the first added line — `co_change_first_addition_and_untracked_reads`.
- An excluded untracked path stays in the listing without a line or a read — `co_change_first_addition_and_untracked_reads`.
- An untracked directory has no first line — `co_change_first_addition_and_untracked_reads`.
- An unreadable untracked regular file in scope fails the listing and names the file — `co_change_first_addition_and_untracked_reads`.
- Each listed path carries its change kind, none for untracked — `co_change_of_cases`, `co_change_first_addition_and_untracked_reads`.
- An unreadable untracked regular file in scope fails the listing and names it in full, with the platform's separators — `co_change_names_an_unreadable_nested_untracked_file_raw`.

## change_adds_of

- Added text is numbered and CRLF terminators are stripped — `change_adds_of_cases`.
- Changed files outside the selection are omitted — `change_adds_filters_and_empty_hunks`.
- A changed path without a regular file is omitted — `change_adds_filters_and_empty_hunks`.
- A changed regular file with no ranges remains with an empty list of additions — `change_adds_filters_and_empty_hunks`.
- An unreadable file with added lines fails the listing and names the file — `change_adds_filters_and_empty_hunks`.
- Added-line ranges start at 1 or later; a `+0,0` hunk adds nothing — `change_adds_of_cases`, `change_adds_filters_and_empty_hunks`.
- A kept regular file that changes gives with every change kind but added and no added range (a rename or a mode change alone included) is also listed as having no added lines; added and untracked files never are, empty or not; a deleted file is not listed — `change_adds_identifies_changed_files_without_ranges`, `change_adds_filters_and_empty_hunks`.
- An unreadable file with added lines fails the listing and names it in full, with the platform's separators — `change_adds_names_an_unreadable_nested_file_raw`.

## line_refs_of

- A missing ripgrep stops either search with NotOnPath for `rg` — `line_refs_requires_rg_for_citations_and_targets`.
- Only selected paths are searched for citations — `line_refs_of_searches_kept_files_and_counts_extension_targets`.
- Targets include paths outside the selection ending in a listed extension, but not paths with another suffix after it — `line_refs_of_searches_kept_files_and_counts_extension_targets`, `line_refs_requires_rg_for_citations_and_targets`.

## script_paths

- A failed listing is unknown; an empty successful listing is known empty — `failed_script_listing_does_not_claim_no_files`.

## resolved_top

- A failed directory resolution names the reported repository top — `an_unresolvable_top_is_named_without_an_exit_code`.

## process_stop

- A missing executable names the unavailable program — `a_program_not_found_is_not_on_path_naming_it`.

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
- A parent step in the target cancels a preceding component and cannot climb above the root — `path_from_rebases_normalized_folders`.
- Current-directory steps and repeated parent steps fold before rebasing, in cwd and folder alike — `path_from_rebases_normalized_folders`.
- Parent steps above the root, or before any part of a relative path, add nothing to the rebased path — `path_from_rebases_normalized_folders`.

## across_drives

- Paths with no Windows prefix are never across drives — `across_drives_without_prefixes`.
- Two paths are across drives when both carry a prefix and the prefixes differ: a drive letter, or a UNC server and share, plain or verbatim, compared case-blind — `across_drives_compares_windows_prefixes` (Windows).
- On Windows a prefix on only one side does not imply different drives — `across_drives_compares_windows_prefixes`.
- Windows device and verbatim volume names are compared without regard to ASCII case — `across_drives_compares_windows_prefixes`.

## rebased_silencer

- A Tao glob with a / that does not start with / moves from the rule file's folder to the run's folder; other silencers come back as given — `rebased_silencer_moves_tao_globs_to_the_run_folder`.
- Across drives or shares a Tao glob containing a slash but not starting with one fails with `cannot rewrite per_file_ignores glob "<glob>" from <rule file's folder> to <settings file's folder>: they are on different drives or shares` — `merged_cmd_refuses_only_globs_needing_a_cross_drive_rewrite`.
- A Tao glob starting with / is absolute and passes as written even across drives or shares — `rebased_silencer_moves_tao_globs_to_the_run_folder`, `merged_cmd_refuses_only_globs_needing_a_cross_drive_rewrite`.

## rebased_tao

- Each Tao silencer is rebased in merge.tao order by rebased_silencer; the first refusal is the error, and the list comes back only when every silencer rebases — `rebased_tao_preserves_order_and_returns_the_first_error` (Windows for the refusal row).

## merged_cmd

- An unreadable settings file fails with its unreadable why alone, never inside the stripped-copy failure; a settings error with no unreadable entry keeps the stripped-copy failure — `merged_cmd_rebases_tao_globs_and_refuses_unreadable_settings`.
- On Windows the first Tao glob that cannot be rebased fails the command before a stripped copy is required or Ruff runs, when the settings are read and when unread settings are passed under project settings — `merged_cmd_refuses_only_globs_needing_a_cross_drive_rewrite`, `run_ruff_merged_refuses_cross_drive_globs_without_running`.
- Absolute and slashless Tao globs pass unchanged across drives — `merged_cmd_refuses_only_globs_needing_a_cross_drive_rewrite`.
- Without settings the isolated command still applies Tao ignores — `merged_cmd_selects_each_rules_settings_and_builds_its_run`.
- The ruff-project rule keeps project settings and ignores even when Tao wins — `merged_cmd_rebases_tao_globs_and_refuses_unreadable_settings`.
- A rule's own settings take precedence over discovered settings and use select rather than extend-select — `merged_cmd_selects_each_rules_settings_and_builds_its_run`.
- Discovered selectors extend the selection and narrowed paths are relative to the settings folder — `merged_cmd_selects_each_rules_settings_and_builds_its_run`.
- Threshold arguments follow selection on the base command before the separately returned targets for batching — `merged_cmd_selects_each_rules_settings_and_builds_its_run`.
- A missing, failed or unread required stripped copy fails the command, naming the settings by their folded path — `merged_cmd_selects_each_rules_settings_and_builds_its_run`, `merged_cmd_rebases_tao_globs_and_refuses_unreadable_settings`.
- A rule config through `..` is passed to ruff by its folded path — `merged_cmd_rebases_tao_globs_and_refuses_unreadable_settings`.
- Unreadable settings fail a Tao-winning rule, before any glob is rebased, but are passed to the project rule — `merged_cmd_rebases_tao_globs_and_refuses_unreadable_settings`.
- Unreadable settings passed to ruff run from the settings file's folder, with Tao's globs rebased to that folder — `merged_cmd_selects_each_rules_settings_and_builds_its_run`, `merged_cmd_rebases_tao_globs_and_refuses_unreadable_settings`.
- On Windows, `--config` carries the settings path without the verbatim disk prefix, for read and unread settings alike — `merged_cmd_strips_verbatim_disk_from_config` (Windows).
- Unreadable settings passed to ruff keep `--select` and give `--config` the resolved path — `merged_cmd_selects_each_rules_settings_and_builds_its_run`, `the_rules_config_is_passed_and_ruff_runs_in_the_folder`, `max_complexity_comes_after_the_rules_config_so_it_wins_over_the_same_key`.

## run_ruff_merged

- Ruff checks targets in batches and returns hits in batch order — `run_ruff_merged_keeps_target_batch_order`.
- Before the run, whichever side wins, a file in the rule's settings chain that is there but cannot be read as text fails the rule with `unreadable_why` naming it; parse errors and an extended file that is not found are left to ruff — `run_ruff_merged_refuses_unreadable_project_settings_without_running`.
- A cross-drive refusal fails the rule with no exit code and no run is made — `run_ruff_merged_refuses_cross_drive_globs_without_running` (Windows).
- Across drives, globs without / run from the settings file's folder with the rule file's folder as an absolute target — `run_ruff_merged_runs_cross_drive_with_slashless_globs_from_the_absolute_base` (Windows).
- An unknown command-line selector gives UnknownCheck — `run_ruff_merged_filters_and_counts_the_check_run`.
- An unknown selector in the configuration gives a failed run, not an unknown check — `an_unknown_selector_in_the_config_is_failed_not_blamed_on_the_check`.
- Unreadable output still counts and preserves the exit code and stderr — `a_run_failed_on_its_output_still_counts`.
- A Tao rule retains only selected diagnostics; the project rule prefixes retained messages with the diagnostic code — `run_ruff_merged_filters_and_counts_the_check_run`.

## group_silenced

- An unreadable settings file stops the group with its unreadable why alone — `group_silenced_refuses_settings_not_read_in_this_check`.
- A settings file the check did not read is refused before any run — `group_silenced_refuses_settings_not_read_in_this_check`.
- A cross-drive refusal precedes a required stripped copy and prevents the silenced run and glob runs — `group_silenced_refuses_cross_drive_globs_without_running`.
- A project glob is run as written; a Tao glob is run only as rebased_silencer rebases it, never unrebased — `group_silenced_rebases_only_the_tao_glob`.
- Each silencer is listed once per affected rule with that rule's count; zero counts are omitted — `group_silenced_counts_only_nonzero_entries_per_rule_without_project_settings`.
- A settings read error stops the group before any run — `group_silenced_refuses_settings_not_read_in_this_check`.
- With no project settings, Tao silencers are evaluated in isolation — `group_silenced_counts_only_nonzero_entries_per_rule_without_project_settings`.
- No project or Tao silencers gives an empty list without running Ruff — `group_silenced_refuses_settings_not_read_in_this_check`.
- Failure to make the stripped copy names the settings file and stops before running Ruff — `group_silenced_refuses_settings_not_read_in_this_check`.
- A missing program or malformed silenced output fails the group — `group_silenced_reports_the_run_or_first_glob_failure`.
- The first failed glob run determines the error instead of returning partial counts — `group_silenced_reports_the_run_or_first_glob_failure`.

## not_taken

- E0602 and renamed_and_removed_lints identify the first quoted lint, accepting underscores for dashes — `not_taken_matches_records`.
- Other codes, an unquoted name or a match only after the first quoted name do not identify a rejected lint — `not_taken_matches_records`.
- `E0602` rejects the check named first in backticks, including a dashed check printed with underscores — `d1_clippy_unknown_requested_lint_is_an_error`, `dashed_unknown_check_is_refused_when_diagnostic_uses_underscores`.
- `renamed_and_removed_lints` rejects the old name, including a dashed spelling, or the removed name — `renamed_allowed_lint_refuses_its_old_name`, `dashed_renamed_check_is_refused_when_diagnostic_uses_underscores`, `removed_lint_refuses_its_own_name`.
- A different first name or a match only in later quoted text does not reject the check — `d1_clippy_unknown_other_lint_does_not_hide_requested_lint`, `renamed_allowed_lint_does_not_refuse_its_new_name`, `removed_lint_reason_does_not_refuse_later_quoted_text`.
- A diagnostic without a backtick does not reject the check — `not_taken_matches_records`.
- Other diagnostic codes do not reject even a matching first name — `not_taken_matches_records`.

## narrow_cmd

- A whole-folder suffix longer than the command's argument list leaves the command unchanged — `narrow_cmd_cases`.
- Engines that cannot narrow or narrow in their own flow keep the command — `narrow_cmd_cases`.
- An empty path request leaves the command unchanged — `narrow_cmd_cases`.
- A mismatched suffix leaves the command unchanged — `narrow_cmd_cases`.
- No eligible paths leave the command unchanged with no separate operands — `narrow_cmd_cases`.
- Flags replace a matching suffix and eligible operands come back separately, protecting option-like paths — `narrow_cmd_cases`.
- An empty suffix appends only flags and returns the operands separately — `narrow_cmd_cases`.

## run_plain_with

- The supplied placement puts each numbered batch after the command's fixed arguments — `plain_with_concatenates_batches_and_counts_one_run`.
- Hits come back in batch order with one character count for all batches — `plain_with_concatenates_batches_and_counts_one_run`.

## run_plain

- A missing program gives NotOnPath without counting or reading output — `a_missing_program_stops_before_counting_or_reading`.
- Invalid or unlisted parameters fail with their reason before launch — `params_the_entry_cannot_use_fail_with_the_param_why_and_nothing_runs`, `a_param_in_neither_list_fails_naming_the_args_and_the_thresholds`.
- An invalid threshold fails without running — `threshold_setup_errors_fail_before_launch`.
- A threshold setup error fails the rule before launch — `threshold_setup_errors_fail_before_launch`.
- A check file has no standard run — `a_check_file_entry_has_no_standard_run_and_nothing_runs`.
- An argument-selected check runs once in the folder with parameters and config and returns counted findings — `the_check_params_and_config_reach_the_command_and_the_run_is_counted_and_read`.
- A check not selected on the command line still selects findings from the answer — `the_check_params_and_config_reach_the_command_and_the_run_is_counted_and_read`.
- An argument threshold follows the parameters and rule config exactly once — `a_threshold_follows_the_params_and_the_rules_config_in_one_run`.
- Without a threshold the ordinary rule config remains — `a_thresholds_entry_with_no_threshold_given_runs_as_args_with_the_rules_config`.
- A file threshold exists during the command and disappears afterward — `a_file_reachs_threshold_file_is_there_during_the_run_and_gone_after`.
- A directory threshold reaches the command through the environment and is cleaned up afterward — `a_dir_reachs_folder_is_in_the_env_during_the_run_and_gone_after`.
- Narrowed operands follow the flags on eligible commands only — `the_check_run_is_narrowed_to_the_hosts_only`.
- The plain run appends each path batch and returns hits in batch order — `with_paths_appends_the_batch_after_the_args`, `plain_with_concatenates_batches_and_counts_one_run`.
- A missing executable stops before counting or reading — `a_missing_program_stops_before_counting_or_reading`.
- An unknown check returns the engine's words after counting the run — `an_unknown_check_stops_with_the_engines_words_after_a_counted_run`.
- A warning about another check does not mark this check unknown — `words_about_another_check_are_left_to_the_reader`.
- Unreadable output fails with the exit code and stderr or the parse reason if stderr is empty — `output_the_reader_cannot_read_fails_with_the_exit_code`.

## threshold_run

- A threshold run's own config (Reach::File, e.g. .swiftlint.yml): a failed look at it (other than nothing there, as `config_missing` says) fails the rule before the engine runs, with `unreadable_why` naming the file and the look error (ADR 0129, ADR 0111) — `threshold_run_failed_look`.
- A file threshold includes the engine's local configuration first only if it is a regular file and the rule supplies none — `a_file_threshold_uses_the_local_config_only_without_an_explicit_one`.
- Failure to write a threshold file reports the engine and the write error — `threshold_write_failures_name_the_engine`.
- Failure to create a threshold folder or write its configuration reports the engine and the error — `threshold_write_failures_name_the_engine`.
- An entry without threshold support gives no settings — `an_entry_without_thresholds_is_none`.
- No supplied threshold gives no settings — `no_threshold_given_is_none`.
- A bad value or mismatched check returns the named parameter reason — `a_refused_threshold_is_the_param_why`.
- An argument setting follows the rule config without changing the environment — `an_arg_reach_gives_the_rules_config_then_the_threshold`.
- Missing config or missing config option omits the config argument — `no_config_argument_when_the_rule_or_the_entry_gives_none`.
- A file setting passes a temporary config that lasts until drop — `a_file_reach_writes_the_setting_and_removes_it_when_dropped`.
- An existing local config precedes the file setting when the rule supplies none — `a_file_reach_passes_the_engines_own_config_first_when_the_rule_gives_none`.
- An explicit rule config replaces the local config — `a_file_reach_passes_the_rules_config_first_and_not_the_engines_own`.
- An absent or non-file local config adds no argument — `a_file_threshold_uses_the_local_config_only_without_an_explicit_one`.
- A directory setting exposes its folder in the environment until drop — `a_dir_reach_writes_the_setting_in_a_folder_named_in_the_env_and_removes_it_when_dropped`.
- A directory setting preserves the rule config argument — `a_dir_reach_still_passes_the_rules_config`.
- Temporary file creation failure names the engine and file error — `threshold_write_failures_name_the_engine`.
- Temporary directory setup failure names the engine and file error — `threshold_write_failures_name_the_engine`.

## TempFile::write

- Failed creation returns the file error and leaves no temporary file — `failed_temp_file_creation_leaves_no_entry`.
- Repeated requests create distinct files with the supplied text — `write_creates_distinct_files_with_the_given_text`.
- The temporary path carries the requested stem and extension — `a_file_reach_writes_the_setting_and_removes_it_when_dropped`.
- Creation failure returns the file error without leaving an entry — `failed_temp_file_creation_leaves_no_entry`.

## TempDir::write

- Failure to create the folder or write its file returns the error and leaves no temporary folder — `failed_temp_dir_creation_leaves_no_entry`.
- A fresh folder contains the single named file with the supplied text — `write_creates_one_named_file_and_cleans_up_invalid_names`.
- Invalid names return Outside without leaving a folder — `write_creates_one_named_file_and_cleans_up_invalid_names`.
- Folder creation failure returns the file error without an entry — `failed_temp_dir_creation_leaves_no_entry`.
- A write failure returns the error and cleans up the folder — `failed_temp_dir_creation_leaves_no_entry`.

## ripgrep_search

- A batch read failure preserves the exit code and reports stderr or, if empty, the reader's reason — `ripgrep_search_reads_each_batch_in_order`.
- Empty input gives no results and starts no search — `ripgrep_search_reads_each_batch_in_order`.
- Paths run in batches sized for a 32,767-character command line and answers come back in batch order — `ripgrep_search_reads_each_batch_in_order`.
- A missing program stops the search as not on PATH — `line_refs_requires_rg_for_citations_and_targets`.
- Another process error fails the search without an exit code — `ripgrep_search_reads_each_batch_in_order`.
- Rejected output preserves the exit code and uses stderr when present — `ripgrep_search_reads_each_batch_in_order`.
- With empty stderr a rejected answer gives the reader's reason even on exit 0 — `ripgrep_search_reads_each_batch_in_order`.
- The first failing batch discards earlier answers and prevents later searches — `ripgrep_search_reads_each_batch_in_order`.

## fields_of

- A final backslash with nothing to escape stays in the last field — `fields_of_matches_records`.
- Unescaped pipes separate fields and a final pipe leaves an empty field — `fields_of_matches_records`.
- Escaped pipes and backslashes become literal characters — `fields_of_matches_records`.
- A backslash quotes even an ordinary next character — `fields_of_matches_records`.
- A lone trailing backslash stays literal — `fields_of_matches_records`.
- Empty input gives one empty field — `fields_of_matches_records`.
- Leading and adjacent separators keep empty fields — `fields_of_matches_records`.

## actionlint_answered

- Counts the characters of each matching raw error object, including internal spaces but not surrounding separators — `actionlint_answered_counts_records`.
- Counts a Unicode character once, not once per byte — `actionlint_answered_counts_records`.
- Adds errors across requested kinds and skips other kinds — `actionlint_answered_counts_records`.
- An unreadable report counts as zero — `actionlint_answered_counts_records`.
- An unreadable kind ends the count without losing earlier matches — `actionlint_answered_counts_records`.

## actionlint_config

- A named config resolves from the rule folder even when absent and overrides discovery — `actionlint_config_cases`.
- Without a named config, the repository top's `.github/actionlint.yaml` wins even when `.yml` also exists — `actionlint_config_cases`.
- With only `.github/actionlint.yml` at the top, returns that file — `actionlint_config_cases`.
- With neither at the top, returns no config even if a subfolder has its own — `actionlint_config_cases`.

## actionlint_reads

- Lists only the rule's readable config relative to its folder when named — `actionlint_reads_lists_applicable_configs`.
- A missing named config yields no paths rather than a discovered substitute — `actionlint_reads_lists_applicable_configs`.
- Discovery lists the top's `.github/actionlint.yaml` ahead of `.yml`, or `.yml` alone — `actionlint_reads_lists_applicable_configs`.
- A subfolder config alone gives no discovered path — `actionlint_reads_lists_applicable_configs`.
- Discovery skips a nonregular candidate and tries the next name — `actionlint_reads_lists_applicable_configs`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `actionlint_reads_lists_applicable_configs`.
- An unreadable explicit config two or more folders deep names the file in its why with one separator per OS — `actionlint_reads_explicit_config_nested_unreadable`.

## actionlint_refusal

- Accepts lowercase ASCII words separated by single hyphens, even for an unknown kind — `actionlint_refusal_cases`.
- Refuses an empty name or a leading, trailing or doubled hyphen — `actionlint_refusal_cases`.
- Refuses characters outside lowercase ASCII letters and separating hyphens, naming the check and required form — `actionlint_refusal_cases`.

## actionlint::config_suppression

- Empty YAML or settings without an `ignore` key pass — `config_suppression_cases`.
- `Ignore` and the value `ignore` do not suppress — `config_suppression_cases`.
- An exact `ignore` key at any depth, including an escaped key, fails without an exit code and names the file, line and key path — `config_suppression_cases`.
- When an anchored setting recurs through an alias, reports the first occurrence — `config_suppression_cases`.
- Duplicate keys fail with the file, line and duplicate name — `config_suppression_cases`.
- A second YAML document fails at its start — `config_suppression_cases`.
- A merge key fails as unreadable even when an earlier key suppresses findings — `config_suppression_cases`.

## integration_args

- `shellcheck` requires and enables only ShellCheck — `integration_args_cases`.
- `pyflakes` requires and enables only pyflakes — `integration_args_cases`.
- Other kinds disable both integrations and require neither program — `integration_args_cases`.

## is_workflow

- Accepts `.yml` and `.yaml` files directly in `.github/workflows` — `is_workflow_cases`.
- Rejects missing, uppercase and other extensions — `is_workflow_cases`.
- Rejects deeper files, nested `.github` folders and files elsewhere — `is_workflow_cases`.

## parse_actionlint

- Keeps only the requested kind in report order with folder-relative path, message and positive coordinates, even on exit 1 — `parse_actionlint_cases`.
- Zero line or column means that coordinate is absent — `parse_actionlint_cases`.
- Omits files outside the rule folder — `parse_actionlint_cases`.
- Clean output or a kind with no matching errors yields no hits — `parse_actionlint_cases`.
- Missing or malformed reports fail with a quote from stderr or, without stderr, stdout — `parse_actionlint_cases`.

## unknown_kind

- A listed kind gives no objection, even at the end of the list — `unknown_kind_cases`.
- An absent kind, including a disabled integration, returns the defined names in report order — `unknown_kind_cases`.
- An empty kinds array reports an empty list of defined names — `unknown_kind_cases`.
- Unreadable output gives no unknown-kind diagnosis — `unknown_kind_cases`.

## advisory_db

- Nonempty `CARGO_HOME` takes precedence and supplies `advisory-db` directly beneath it — `advisory_db_cases`.
- Missing or empty `CARGO_HOME` selects `.cargo/advisory-db` under the platform home — `advisory_db_cases`.
- With neither variable nonempty, reports not available naming both variables and ignores the other platform's home — `advisory_db_cases`.

## cargo_audit_answered

- `all` counts raw vulnerability and warning records in characters, not bytes — `cargo_audit_answered_records`.
- A kind or advisory ID selects matching records only, counting overlapping selections once — `cargo_audit_answered_records`.
- Records without an advisory contribute nothing even for `all` — `cargo_audit_answered_records`.
- An unreadable report counts as zero — `cargo_audit_answered_records`.
- A malformed advisory stops the count after earlier records, with vulnerabilities before warnings — `cargo_audit_answered_records`.

## cargo_audit_cmd

- Runs `cargo-audit audit` in the given folder against its `Cargo.lock` and the supplied database, requesting JSON without fetching or checking yanked crates — `cargo_audit_cmd_cases`.

## cargo_audit_reads

- The rule folder's `.cargo/audit.toml` wins over the home copy — `cargo_audit_reads_cases`.
- Otherwise a nonempty `CARGO_HOME` selects its `audit.toml` instead of the platform home's copy — `cargo_audit_reads_cases`.
- Without `CARGO_HOME`, uses the platform home's `.cargo/audit.toml`, not an ancestor's config — `cargo_audit_reads_cases`.
- Empty `CARGO_HOME` also falls back to the platform home — `cargo_audit_reads_cases`.
- Relative home paths resolve from the rule folder — `cargo_audit_reads_cases`.
- With no config file in either location, lists nothing — `cargo_audit_reads_cases`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `cargo_audit_reads_cases`.
- An unreadable config under a relative CARGO_HOME written with '/' two folders deep names the file in its why with one separator per OS — `cargo_audit_reads_cargo_home_nested_unreadable`.

## cargo_audit_refusal

- Accepts `all`, `vulnerability`, `unmaintained`, `unsound` and `notice` — `cargo_audit_refusal_cases`.
- Accepts `RUSTSEC-` followed by two groups of four ASCII digits separated by a hyphen — `cargo_audit_refusal_cases`.
- Refuses `yanked` because the crates.io index is not fetched — `cargo_audit_refusal_cases`.
- Refuses empty or unknown kinds, wrong case and malformed IDs with the allowed forms — `cargo_audit_refusal_cases`.

## lock_listed

- Another engine or an unresolved folder gives no stop and no lock lookup — `lock_listed_cases`.
- A present in-scope `Cargo.lock` lets the rule proceed — `lock_listed_cases`.
- A missing lock gives no files — `lock_listed_cases`.
- A present lock outside the rule paths also gives no files — `lock_listed_cases`.

## parse_cargo_audit

- `all`, the advisory ID or `vulnerability` selects a vulnerability even on exit 1 — `parse_cargo_audit_cases`.
- Warning kind or advisory ID selects a warning — `parse_cargo_audit_cases`.
- Clean reports and unmatched kinds yield no hits — `parse_cargo_audit_cases`.
- Records without an advisory yield no hit — `parse_cargo_audit_cases`.
- For `all`, vulnerabilities precede warnings and warning groups follow key order — `parse_cargo_audit_cases`.
- Hits name `Cargo.lock` without coordinates and give the advisory ID, package, version and title — `parse_cargo_audit_cases`.
- Patched ranges appear as upgrade alternatives joined by `or` — `parse_cargo_audit_cases`.
- An empty patch list reports no patched version — `parse_cargo_audit_cases`.
- Missing version information also reports no patched version — `parse_cargo_audit_cases`.
- Nondefault settings reject the report and identify the changed setting and value — `parse_cargo_audit_cases`.
- Missing settings keys compare as null and multiple differences appear in key order — `parse_cargo_audit_cases`.
- Invalid or absent JSON fails quoting stderr or, without stderr, stdout — `parse_cargo_audit_cases`.

## cargo_inputs

- Lists readable `.cargo` configs from the working folder upwards before home config and manifests — `cargo_inputs_cases`, `cargo_metadata_reads_cases`.
- In each folder `config` wins over `config.toml` — `cargo_metadata_reads_cases`.
- Nonempty `CARGO_HOME` supplies the home config directory — `cargo_metadata_reads_cases`.
- Without `CARGO_HOME`, checks `.cargo` in the platform home — `cargo_inputs_cases`.
- Empty `CARGO_HOME` falls back to the platform home and relative home paths resolve from the working folder — `cargo_inputs_cases`.
- With no manifests, returns just the discovered configs — `cargo_inputs_cases`.
- Skips absent or nonregular manifests; an unreadable one fails the reads list — `cargo_inputs_cases`.
- Keeps a readable manifest with invalid TOML but adds no workspace for it — `cargo_inputs_cases`.
- A manifest declaring its own workspace adds no ancestor manifest — `cargo_inputs_cases`.
- An explicit package workspace selects its manifest relative to the package instead of an ancestor — `cargo_inputs_cases`.
- An unreadable explicit workspace fails the reads list — `cargo_inputs_cases`.
- Otherwise adds the enclosing workspace manifest, if present, after the package manifest — `cargo_inputs_cases`, `cargo_metadata_reads_cases`.
- Ancestor search skips non-workspace manifests and stops at the nearest workspace — `cargo_inputs_cases`.
- An unreadable `.cargo` config fails the reads list — `cargo_inputs_cases`.
- An unreadable workspace root named by a relative package.workspace names its Cargo.toml with one separator per OS; an absolute package.workspace is used as written — `cargo_inputs_workspace_root_separators`.
- An unreadable config under a relative home written with '/' two folders deep names the file in its why with one separator per OS — `cargo_inputs_home_nested_unreadable`.

## joined_unless_rooted

- A '/' path is joined below the folder one part at a time; a rooted or drive-prefixed path is used as written — `joined_unless_rooted_keeps_rooted_text`.

## cargo_metadata_cmd

- Without a manifest, requests offline format-1 Cargo metadata without dependencies in the specified folder — `cargo_metadata_cmd_cases`.
- A supplied manifest adds `--manifest-path` and the given path — `cargo_metadata_cmd_cases`.

## cargo_metadata_reads

- Resolves listed manifests from the rule folder and includes applicable Cargo configs before the package and workspace manifests — `cargo_metadata_reads_cases`.
- Without an enclosing workspace, lists the available config and package manifest alone — `cargo_metadata_reads_cases`.
- An empty file list still includes applicable Cargo configs — `cargo_metadata_reads_cases`.
- A config the engine would read that is there but unreadable fails the reads list — `cargo_inputs_cases`.
- A listed Cargo.toml two or more folders deep that cannot be read names the file in its why with one separator per OS — `cargo_metadata_reads_nested_unreadable_manifest_two_deep`.

## is_cargo_manifest

- Accepts the exact filename `Cargo.toml` at the root or below it — `is_cargo_manifest_cases`.
- Rejects other names, case variants and a match only in the directory name — `is_cargo_manifest_cases`.

## parse_cargo_metadata

- Returns package names, IDs and corresponding manifests in output order — `parse_cargo_metadata_cases`.
- Only packages whose IDs appear among the default members are marked default — `parse_cargo_metadata_cases`.
- Includes path dependencies even for development and accepts an empty dependency list — `parse_cargo_metadata_cases`.
- Dependencies with absent or null paths contribute no path — `parse_cargo_metadata_cases`.
- A non-string, non-null dependency path fails the read — `parse_cargo_metadata_cases`.
- An invalid manifest path fails the package read quoting the output — `parse_cargo_metadata_cases`.
- Missing package name or ID fails quoting the output — `parse_cargo_metadata_cases`.
- Missing or non-array dependencies fail quoting the output — `parse_cargo_metadata_cases`.
- Missing `workspace_default_members` fails quoting the output — `parse_cargo_metadata_cases`.
- A default member that is not a string fails the read — `parse_cargo_metadata_cases`.

## workspace_manifests

- Returns absolute `Cargo.toml` paths in package order regardless of unrelated package fields — `workspace_manifests_cases`.
- An empty packages array on success returns no paths — `workspace_manifests_cases`.
- An unsuccessful exit fails even with JSON and quotes the output — `workspace_manifests_cases`.
- Invalid JSON fails quoting the output — `workspace_manifests_cases`.
- Missing or non-array packages fail quoting the output — `workspace_manifests_cases`.
- A relative path or a filename other than `Cargo.toml` fails the read — `workspace_manifests_cases`.
- A missing or non-string manifest path fails the whole read — `workspace_manifests_cases`.

## clang_tidy_cmd

- Runs quietly in the given folder with only the named check enabled and warnings-as-errors disabled — `clang_tidy_cmd_cases`.
- With no config passes `--config={}` — `clang_tidy_cmd_cases`.
- A named config supplies `--config-file` instead — `clang_tidy_cmd_cases`.
- Appends files in order under the working folder, including names beginning with a dash — `clang_tidy_cmd_cases`.

## clang_tidy_refusal

- Accepts one ASCII letter-led name with letters, digits, hyphens, periods or underscores — `clang_tidy_refusal_cases`.
- Refuses empty names and names starting with a dash or digit — `clang_tidy_refusal_cases`.
- Refuses globs, lists and embedded spaces, identifying the invalid check — `clang_tidy_refusal_cases`.

## clang_tidy_version

- On success reads the digit-led word after `version` even below a banner — `clang_tidy_version_reads_the_word_after_version`.
- Trims trailing commas and closing parentheses from the version word — `clang_tidy_version_reads_the_word_after_version`.
- A missing or nonnumeric-leading word after the first `version` gives no version even if a later line is valid — `clang_tidy_version_reads_the_word_after_version`.
- An unsuccessful probe or output without `version` gives no version — `clang_tidy_version_reads_the_word_after_version`.

## is_c_source

- Accepts `c`, `cc`, `cpp`, `cxx`, `c++`, `m` and `mm` extensions — `is_c_source_cases`.
- Rejects headers, uppercase variants, absent extensions and other languages — `is_c_source_cases`.

## no_compile_database

- A database load error on stderr names the quoted source file even on exit zero — `no_compile_database_cases`.
- Without a usable file line reports an unspecified input file — `no_compile_database_cases`.
- A file line alone or empty stderr gives no database complaint — `no_compile_database_cases`.

## parse_clang_tidy

- On success a matching warning yields a relative path, line, column and message without the tag — `parse_clang_tidy_capture_cases`.
- A match anywhere in a comma-separated tag selects the diagnostic — `parse_clang_tidy_cases`.
- A tagged error on exit zero also yields a hit — `parse_clang_tidy_cases`.
- Notes, snippets and diagnostics for other checks give no hits — `parse_clang_tidy_cases`.
- Missing tags or nonnumeric coordinates give no hits — `parse_clang_tidy_cases`.
- Multiple matching diagnostics retain output order — `parse_clang_tidy_cases`.
- Skips absolute paths outside the folder — `parse_clang_tidy_cases`.
- A relative path fails only for a matching diagnostic — `parse_clang_tidy_cases`.
- An unsuccessful exit quotes the first stdout error line ahead of progress on stderr — `parse_clang_tidy_cases`.
- Without an error line an unsuccessful exit quotes the available output — `parse_clang_tidy_cases`.

## run_clang_tidy

- Never batched; a command line past 32,767 characters fails the rule before clang-tidy runs, naming the limit — `run_clang_tidy_scopes_sources_and_stops_on_failure`.
- A violation with a compile database or compile flags returns its location and message — `violation_with_compile_database`, `violation_with_compile_flags`.
- A clean source with a database yields no hits — `clean_file_with_compile_database`.
- Failure to discover repository sources stops the run — `run_clang_tidy_scopes_sources_and_stops_on_failure`.
- No applicable translation unit stops the run with no files — `no_c_file_precedes_missing_engine`.
- With mixed paths only in-scope translation units go to clang-tidy — `run_clang_tidy_scopes_sources_and_stops_on_failure`.
- A failed command launch stops the run without parsing findings — `run_clang_tidy_scopes_sources_and_stops_on_failure`.
- No enabled checks reports an unknown check — `unknown_check_is_not_available`.
- Missing compilation settings report not available rather than findings — `missing_compile_database_is_not_available`.
- A parse failure preserves the exit code and stderr, falling back to the parse reason when stderr is empty — `the_engines_stderr_is_the_failure_text_when_it_wrote_any`, `with_no_stderr_the_parsers_why_is_the_failure_text`.

## unknown_check

- Returns `Error: no checks enabled.` for an exact stderr line after trimming whitespace — `unknown_check_cases`.
- The same words inside a longer line or unrelated stderr give no diagnosis — `unknown_check_cases`.

## cargo_root

- `root_holding` for Cargo.toml with no top: a file sets the root, nothing there goes on to the parent, and any other look error fails the rule (ADR 0132) — `hits_clippy_failed_look_at_cargo_root`.
- Looks for `Cargo.toml` through Files; a manifest Files reads as a file in the folder itself gives that folder — `cargo_root_uses_the_nearest_manifest_file`, `the_folder_itself_when_it_holds_a_cargo_toml`.
- Otherwise the nearest ancestor with a manifest wins — `cargo_root_uses_the_nearest_manifest_file`, `the_nearest_ancestor_wins_over_one_further_up`.
- A folder named `Cargo.toml` does not count — `cargo_root_uses_the_nearest_manifest_file`, `a_folder_named_cargo_toml_does_not_count`.
- No manifest at or above the folder gives no root — `cargo_root_uses_the_nearest_manifest_file`, `none_when_no_ancestor_holds_one`.

## allow_names_check

- An `allow` item equal to a lint check, as written or with `-` read as `_` on either side, gives the why naming the param, the check and the item (SPEC-engines, params.allow into clippy) — `an_allow_naming_the_rules_own_check_is_the_why_and_any_other_is_none`.
- Another lint, no `allow`, an `allow` that is not a list, and the check `warnings` give none — `an_allow_naming_the_rules_own_check_is_the_why_and_any_other_is_none`.

## clippy_answered

- Counts matching raw lines in characters including line endings and counts Unicode once per character — `clippy_answered_counts_records`.
- Adds lines for all requested checks, ignoring unrelated records and the completion line — `clippy_answered_counts_records`.
- An unreadable record anywhere cancels the whole count — `clippy_answered_counts_records`.
- Missing completion or a failed build yields zero — `clippy_answered_counts_records`.
- A rejected check cancels earlier matches — `clippy_answered_counts_records`.

## clippy_matches

- A named lint matches its code with dashes read as underscores regardless of level — `clippy_matches_matches_records`.
- An unrelated code does not match a named lint — `record_answers_any_requested_check_with_a_code`.
- `warnings` matches the warning level alone, not an error even with code `warnings` — `clippy_matches_matches_records`.

## clippy_reads

- No Cargo root at or above the rule folder yields no paths — `clippy_reads_cases`.
- Lists package and workspace manifests before the enclosing Clippy config — `clippy_reads_cases`.
- Includes distinct nested package roots found from the listed sources in sorted order — `clippy_reads_cases`.
- Searches upward from each root and prefers `.clippy.toml` to `clippy.toml` in the same directory — `clippy_reads_cases`.
- `CLIPPY_CONF_DIR` replaces the package config search origins — `clippy_reads_cases`.
- A directory threshold keeps the Cargo inputs but omits Clippy config — `clippy_reads_cases`.
- A failed Cargo.toml look fails the reads list and never goes on to the parent — `clippy_reads_cases`.
- A config the engine would read that is there but unreadable fails the reads list — `clippy_reads_cases`.
- A nested Cargo.toml two or more folders below the rule's folder that cannot be read names the file in its why with one separator per OS — `clippy_reads_nested_unreadable_cargo_two_deep`.
- An unreadable config under a relative CLIPPY_CONF_DIR written with '/' two folders deep names the file in its why with one separator per OS — `clippy_reads_conf_dir_nested_unreadable`.

## clippy_records

- A successful build returns nonblank records in order with original line endings — `clippy_records_validates_the_whole_output`.
- A malformed line rejects the output even after completion — `clippy_records_validates_the_whole_output`.
- A rejected requested check names the check and diagnostic before any later malformed line — `clippy_records_validates_the_whole_output`.
- A failed build is rejected as FailedBuild carrying the build's error lines (build_error_lines) — `clippy_records_validates_the_whole_output`.
- A completion record without a success flag counts as a failed build: FailedBuild with its error lines — `clippy_records_validates_the_whole_output`.
- When completion records disagree the last one decides success — `clippy_records_validates_the_whole_output`.
- No completion record, including empty output, is an error — `clippy_records_validates_the_whole_output`, `output_with_no_build_finished_record_is_a_parse_error`.

## build_error_lines

- Writes every failed member's first error line, in the order printed, then the others to 18 lines, then '+N more'; a repeated line is written once — `build_error_lines_names_every_failed_member`.

## error_line

- One line: '<member>: <file>:<line>:<col>: error[<code>]: <message>'; no location without a primary span, no [code] without a code — `error_line_writes_what_the_message_has`.

## member_of

- The member is the package name in package_id, whichever form cargo writes — `member_of_reads_the_package_name_of_each_id_form`.

## clippy_entry

- clippy runs as `cargo clippy --all-targets --keep-going --message-format=json --quiet --` over all targets in the Cargo root — `runs_cargo_clippy_json_over_all_targets_with_the_lint_warned_in_the_cargo_root`.

## clippy_refusal

- Refuses `rustdoc::` checks by name because Clippy cannot run them — `rustdoc_lints_are_refused_but_clippy_lints_and_warnings_are_not`.
- Other checks including `warnings` pass — `rustdoc_lints_are_refused_but_clippy_lints_and_warnings_are_not`.

## help_names

- Collects first words in order from every matching section, replacing dashes with underscores — `lint_checks_reads_every_lint_checks_section_with_dashes_as_underscores`, `lint_groups_reads_every_lint_groups_section`.
- An absent title gives no names — `a_title_with_no_section_reads_nothing`.
- Text before the dashed divider contributes no names — `rows_before_the_dashes_row_are_not_names`.
- A blank line ends the table — `a_blank_line_ends_the_table`.

## is_rust_source

- Accepts a final lowercase `.rs`, including build scripts — `is_rust_source_cases`.
- Rejects uppercase, longer or missing extensions and `.rs` followed by another extension — `is_rust_source_cases`.

## known_lint

- A listed rustc or Clippy lint is known — `a_listed_lint_is_known`.
- Dashes in the check match underscores in the list — `a_dashed_name_is_read_with_underscores`.
- `warnings` is known even with an empty list — `warnings_is_known_though_not_listed`.
- Other unlisted names are unknown — `an_unlisted_name_is_not_known`.

## lint_group

- Listed names count as groups, including newly listed groups — `a_listed_group_is_a_group`.
- Dashes in a check match underscores in a group name — `a_dashed_check_is_read_with_underscores`.
- `warnings` is never a group even when listed — `warnings_is_not_a_group_even_when_listed`.
- An unlisted name or empty list gives no group match — `a_check_not_in_the_list_is_not_a_group`.

## lint_groups_cmd

- Requests `clippy-driver -W help` in the Cargo root — `runs_clippy_driver_w_help_in_the_cargo_root`.

## locate_workspace_cmd

- Requests `cargo locate-project --workspace --message-format plain` in the Cargo root without environment changes, stdin or timeout — `runs_cargo_locate_project_for_the_workspace_as_plain_text_in_the_cargo_root`.

## parse_clippy

- A named lint keeps its own message and primary location, not unrelated diagnostics — `only_the_requested_lint_becomes_a_hit`, `another_check_picks_its_own_message`.
- A dashed lint matches an underscored diagnostic — `d1_clippy_dashed_lint_matches_underscored_diagnostics`.
- A named lint still matches at error level — `one_lint_keeps_its_code_at_error_level`.
- `warnings` prefixes each distinct coded warning with its code — `warnings_keeps_every_coded_warning_once_with_its_code_in_front`.
- `warnings` skips errors, notes and warnings without codes — `warnings_skips_error_and_note_levels_even_with_a_code`, `warnings_skips_a_codeless_warning_that_has_a_primary_span`.
- Messages without a primary span yield no hit — `a_message_with_no_primary_span_is_skipped`.
- With multiple primary spans only the first supplies the location — `hits_keep_output_order`.
- Paths become relative to the rule folder and paths outside it are skipped — `paths_are_made_relative_to_a_folder_below_the_cargo_root`, `a_message_outside_the_folder_is_skipped`.
- Distinct hits keep output order and repeated target hits appear once — `hits_keep_output_order`, `one_lint_over_all_targets_is_one_hit_with_the_message_unchanged`.
- A clean build returns no hits — `a_clean_run_is_an_empty_answer`.
- Successful build records give an answer even with a nonzero exit — `a_non_zero_exit_with_parseable_output_is_an_answer`.
- A failed build gives a parse error quoting stderr — `a_failed_build_is_a_parse_error_quoting_stderr`.
- Missing completion gives a parse error — `output_with_no_build_finished_record_is_a_parse_error`.
- A non-JSON line fails with a quote from stdout when stderr is empty, limited to 200 bytes — `a_non_json_line_is_a_parse_error_quoting_stdout_when_stderr_is_empty`, `the_quote_is_the_first_200_bytes`.
- An unknown requested lint fails by name while another unknown lint leaves the answer intact — `d1_clippy_unknown_requested_lint_is_an_error`, `d1_clippy_unknown_other_lint_does_not_hide_requested_lint`.
- A deprecated group, renamed old lint or removed lint fails with its diagnostic — `d1_clippy_deprecated_bare_group_is_an_error`, `renamed_allowed_lint_refuses_its_old_name`, `removed_lint_refuses_its_own_name`.

## parse_lint_groups

- Returns rustc and Clippy groups in order with dashes changed to underscores — `reads_rustc_and_clippy_groups_with_dashes_as_underscores`, `reads_thirteen_rustc_and_ten_clippy_groups_in_order`.
- Excludes names listed only as lint checks — `reads_no_lint_from_the_lint_checks_sections`.
- Nonzero exit fails even with a group listing — `a_non_zero_exit_is_an_error`.
- Missing group sections fail quoting the output — `help_without_a_groups_section_is_an_error_quoting_it`.
- A group section without rows also fails — `a_groups_section_with_no_rows_is_an_error`.

## parse_lints

- Returns rustc and Clippy lint names with dashes changed to underscores — `reads_rustc_and_clippy_lints_with_dashes_as_underscores`.
- Names outside the lint check sections do not count — `reads_no_group_and_no_rustdoc_lint`.
- Nonzero exit fails even with a lint listing — `a_non_zero_exit_is_an_error`.
- Help without lint checks fails quoting the output — `help_without_lints_is_an_error_quoting_it`.
- A lint checks section with no rows and no other lints also fails — `help_without_lints_is_an_error_quoting_it`.

## parse_locate_workspace

- Returns the parent of the absolute workspace `Cargo.toml` after trimming surrounding whitespace — `the_captured_output_names_the_workspace_root_folder`, `surrounding_whitespace_is_trimmed`.
- An unsuccessful exit fails quoting output even if a path was printed — `a_non_zero_exit_is_a_parse_error_quoting_stderr`, `a_non_zero_exit_with_a_path_printed_is_still_a_parse_error`.
- Empty output fails — `empty_output_is_a_parse_error`.
- A relative path fails with the path quoted — `a_relative_path_is_a_parse_error_quoting_it`.
- An absolute path ending in another name fails — `a_path_not_ending_in_cargo_toml_is_a_parse_error`.

## read_record

- An unreadable record gives no result — `read_record_keeps_only_compiler_messages`.
- A compiler message retains its payload — `read_record_keeps_only_compiler_messages`.
- Other records survive with their message cleared — `read_record_keeps_only_compiler_messages`.

## Record::answers

- Any matching check suffices, including a dashed check for an underscored error code — `record_answers_any_requested_check_with_a_code`.
- An unrelated code answers none of the named checks — `record_answers_any_requested_check_with_a_code`.
- `warnings` accepts a coded warning but not a note or a codeless warning — `record_answers_any_requested_check_with_a_code`.
- A record without a message answers no check — `record_answers_any_requested_check_with_a_code`.

## check_exit

- Exit 0 accepts the analysis — `check_exit_cases`.
- Exit 2 accepts warnings — `check_exit_cases`.
- Exit 3 accepts errors — `check_exit_cases`.
- Any other exit gives a parse error naming the code and quoting the start of the output — `check_exit_cases`, `parse_dart_keeps_the_checks_diagnostics_and_rejects_invalid_output`.
- No exit code gives a signal error with the start of the output — `check_exit_cases`.

## dart_answered

- A matching code counts the original line in characters, including escapes and its line ending — `dart_answered_counts_records`.
- Multiple checks count lines matching any code regardless of ASCII case — `dart_answered_counts_records`.
- No matching code counts zero — `dart_answered_counts_records`.
- A malformed record anywhere discards the whole count — `dart_answered_counts_records`.
- An unsuccessful exit or signal counts zero even with matching records — `dart_answered_counts_records`.

## dart_diagnostics

- Each diagnostic keeps its original line in order, including CRLF or an unterminated last line — `dart_diagnostics_cases`.
- Empty lines contribute no records — `dart_diagnostics_cases`.
- Empty successful output gives no records — `parse_dart_keeps_the_checks_diagnostics_and_rejects_invalid_output`.
- An invalid exit takes precedence over malformed text — `dart_diagnostics_cases`.
- The first malformed nonempty line fails the output and is quoted without its line ending — `dart_diagnostics_cases`.

## dart_reads

- No package manifest gives no paths — `dart_reads_cases`.
- A package without options gives just its pubspec — `dart_reads_cases`.
- Governing, included and nested options join the pubspec in the read set — `dart_reads_cases`.
- A failed pubspec.yaml look fails the reads list naming pubspec.yaml; a failure to collect options fails it with that why — `dart_reads_cases`.

## dart_refusal

- A single lowercase ASCII letter is enough — `dart_refusal_accepts_one_lower_case_code`.
- Further lowercase letters, digits and underscores are accepted — `dart_refusal_accepts_one_lower_case_code`.
- Empty names and names starting with a digit, underscore or capital are refused by name — `dart_refusal_accepts_one_lower_case_code`.
- Separators, spaces, globs and other characters outside the code alphabet are refused — `dart_refusal_accepts_one_lower_case_code`.

## include_targets

- A top-level include returns its decoded scalar, including quoted or escaped YAML keys — `include_targets_cases`.
- Block and flow lists return scalar targets in order — `include_targets_cases`.
- A missing, nested or differently named key contributes nothing — `include_targets_cases`.
- A null include names no target — `include_targets_cases`.
- A quoted empty string names one empty target — `include_targets_cases`.
- Invalid YAML returns the line of the error — `include_targets_cases`.

## is_dart_source

- An exact final dart extension qualifies even with punctuation in the name — `is_dart_source_cases`.
- Different case, a longer or different extension, or no extension does not qualify — `is_dart_source_cases`.

## kind_of

- A silent successful probe identifies a lint — `kind_of_cases`.
- An undefined lint warning alone identifies a diagnostic — `kind_of_cases`.
- An unrecognized code takes precedence over an undefined lint and returns the analyzer's message as UnknownCheck — `kind_of_cases`.
- On exit 0 or 2, short or unrelated lines alone leave the check classified as a lint — `kind_of_cases`.
- Other exits fail with the check, exit code and stderr — `kind_of_cases`.
- A signal fails with no code — `kind_of_cases`.

## lint_enabled

- A matching list item under linter rules enables the lint, including quoted, escaped and flow items — `lint_enabled_cases`.
- A plain true boolean under the lint name enables it — `lint_enabled_cases`.
- An included file can enable a lint even when the governing file sets only its severity — `lint_enabled_cases`.
- Empty options, comments, unrelated keys, other lints and severity alone do not enable it — `lint_enabled_cases`.
- False, null or an unknown value defeats a positive declaration — `lint_enabled_cases`.
- Quoted or string-tagged true does not enable a lint — `lint_enabled_cases`.
- An unreadable file or duplicate key invalidates the chain's evidence — `lint_enabled_cases`.

## missing_packages

- With package config present a missing URI remains an ordinary diagnostic — `missing_packages_cases`.
- Without config the first unresolved package import makes analysis unavailable and names the URI and dart pub get — `missing_packages_cases`.
- A missing options include without config also gives the URI and recovery command — `missing_packages_cases`.
- A relative import, unrelated diagnostics or empty output do not stop analysis — `missing_packages_cases`.
- Short lines, unfamiliar messages and unterminated URI quotes are skipped — `missing_packages_cases`.

## options_suppression

- Clean or empty options, comments and longer words pass — `options_suppression_cases`.
- An exclude key anywhere fails regardless of case, including in an included file — `options_suppression_cases`.
- An ignore value fails regardless of case, quoting, escapes or YAML layout — `options_suppression_cases`.
- An ignore list item also fails and is shown as an item — `options_suppression_cases`.
- Unreadable YAML fails without an exit code and names the file and line — `options_suppression_cases`.
- When several files hide findings only the first failing file is reported — `options_suppression_cases`.

## package_path

- A package URI resolves under the named package's local file root and package directory — `package_path_cases`.
- A relative root starts at the config directory and keeps parent components on Unix — `package_path_cases`.
- An absent package directory defaults to lib and percent escapes decode in the root and target — `package_path_cases`.
- Windows drive roots become native paths, including lowercase drives, encoded colons and the drive root itself — `package_path_cases`.
- Windows relative roots resolve parent components under a verbatim drive path — `package_path_cases`.
- Unix keeps the leading slash on a drive-shaped file URI — `package_path_cases`.
- A non-package URI or one without the separating slash gives no path — `package_path_cases`.
- Invalid JSON or an unknown package gives no path — `package_path_cases`.
- A missing or non-array packages field gives no path — `package_path_cases`.
- A non-string root gives no path — `package_path_cases`.
- A missing root or a present non-string package directory gives no path — `package_path_cases`.
- A file authority, four-slash network root or another scheme gives no path — `package_path_cases`.
- A non-hex escape gives no path — `package_path_cases`.
- A truncated escape or decoded bytes outside UTF-8 give no path — `package_path_cases`.

## parse_dart

- Matching codes yield ordered hits with decoded path, line, column and message regardless of ASCII case — `parse_dart_keeps_the_checks_diagnostics_and_rejects_invalid_output`.
- Relative paths resolve from the working directory and paths inside a subfolder become relative to it — `parse_dart_keeps_the_checks_diagnostics_and_rejects_invalid_output`.
- Outside paths and other codes give no hits — `parse_dart_keeps_the_checks_diagnostics_and_rejects_invalid_output`.
- Exit 0 accepts both empty output and informational findings — `parse_dart_keeps_the_checks_diagnostics_and_rejects_invalid_output`.
- A malformed record fails even when its code was not requested — `parse_dart_keeps_the_checks_diagnostics_and_rejects_invalid_output`.
- An invalid exit or signal fails even with otherwise usable output — `parse_dart_keeps_the_checks_diagnostics_and_rejects_invalid_output`.

## ProbeDir::drop

- Dropping the probe removes its folder including files added later — `probe_dir_drop_cases`.
- Cleanup tolerates an already absent folder — `probe_dir_drop_cases`.

## ProbeDir::new

- A fresh probe folder contains each named file with its supplied text — `probe_dir_new_cases`.
- No files still creates a probe folder — `probe_dir_new_cases`.
- Folder creation failure returns the file error — `probe_dir_new_cases`.
- A failed write returns the error and removes the partially populated folder — `probe_dir_new_cases`.

## probe_files

- The first file declares a dependency-free Dart 3 probe package — `probe_files_cases`.
- The second configures the check as both an analyzer warning and an enabled lint — `probe_files_cases`.

## pubspec_root

- `root_holding` for pubspec.yaml: a file sets the root, nothing there goes on to the parent, and any other look error fails the rule (ADR 0132) — `run_dart_failed_look_fails_the_rule`.
- A manifest in the starting folder identifies that folder, including a link to a file — `pubspec_root_cases`.
- The search reaches the repository top but never goes above it — `pubspec_root_cases`.
- A missing manifest or directory named pubspec.yaml does not qualify — `pubspec_root_cases`.
- With several qualifying manifests the closest one wins — `pubspec_root_cases`.

## read_diagnostic

- Eight fields yield the decoded code, path, line, column and message — `read_diagnostic_cases`.
- Too few fields give no diagnostic — `read_diagnostic_cases`.
- Extra unescaped fields give no diagnostic — `read_diagnostic_cases`.
- An invalid line gives no diagnostic — `read_diagnostic_cases`.
- An invalid column gives no diagnostic — `read_diagnostic_cases`.
- Line and column accept zero through the unsigned 32-bit maximum and reject overflow — `read_diagnostic_cases`.

## run_dart

- A failed look at pubspec.yaml while choosing the root fails the rule with `unreadable_why`, never a parent root (ADR 0132) — `run_dart_failed_look_fails_the_rule`.
- Analysis takes narrowed paths in batches and returns hits in batch order — `run_dart_keeps_analysis_batch_order_after_one_probe`.
- Failure to locate the repository stops analysis — `run_dart_stops_at_the_first_failure_and_narrows_only_analysis`.
- No manifest through the repository top makes Dart unavailable — `dart_not_available_and_settling`.
- An unlistable folder makes analysis unavailable and identifies the folder — `dart_unlistable_folder`.
- Out-of-repository governing options or local includes fail even through a symlink — `dart_suppressions`, `dart_symlinked_folder_outside`.
- Suppressions in governing, included or nested options fail the rule — `dart_suppressions`.
- An unresolved package include makes analysis unavailable with a fetch instruction — `dart_not_available_and_settling`.
- Probe folder or file creation failure fails the rule without an exit code — `run_dart_stops_at_the_first_failure_and_narrows_only_analysis`.
- A probe process failure or invalid probe exit stops the rule before analysis — `run_dart_stops_at_the_first_failure_and_narrows_only_analysis`.
- An unknown code makes the check unavailable by name — `dart_not_available_and_settling`.
- A lint without governing options is unavailable — `dart_not_available_and_settling`.
- A lint missing from any governing chain is unavailable and names the offending file — `dart_not_available_and_settling`.
- Enabled lints and diagnostics produce the matching findings or a clean result — `dart_findings`.
- A path selection narrows the analysis command but not the probe — `the_command_is_narrowed_to_the_paths_given`, `run_dart_stops_at_the_first_failure_and_narrows_only_analysis`.
- An analysis process failure stops the rule — `run_dart_stops_at_the_first_failure_and_narrows_only_analysis`.
- An unfetched package import makes analysis unavailable and suggests dart pub get — `dart_not_available_and_settling`.
- Analysis leaves the existing package configuration unchanged — `dart_package_config_is_unchanged`.
- Unreadable analyzer output fails with the analysis exit code — `run_dart_stops_at_the_first_failure_and_narrows_only_analysis`.
- A failed look at `.dart_tool/package_config.json` fails the rule naming it, not the dart pub get stop — `run_dart_failed_look_fails_the_rule`.

## detekt_answered

- A rule counts only its matching SARIF result text — `detekt_answered_records`.
- A set or several checks count all matching results — `detekt_answered_records`.
- An unreadable result ends the count but preserves earlier matches — `detekt_answered_records`.
- An unreadable log or no selected rules counts zero — `detekt_answered_records`.

## detekt_args

- Input files become comma-separated operands in order, even for option-like names — `detekt_args_cases`.
- A repository config precedes the generated layer and the report path carries the SARIF prefix — `detekt_args_cases`.
- Without repository config the generated layer stands alone — `detekt_args_cases`.
- Verbatim drive paths for configs and reports become plain disk paths — `detekt_args_cases`.
- A comma or semicolon in an input or config path fails with the offending path — `detekt_args_cases`.

## detekt_code

- Windows exit 1 becomes 2 with a report and the weighted-issues closing line — `detekt_code_cases`.
- Without a report Windows exit 1 stays 1 — `detekt_code_cases`.
- Without the closing line Windows exit 1 stays 1 — `detekt_code_cases`.
- Other Windows exits and missing codes stay unchanged — `detekt_code_cases`.
- Off Windows even a report and closing line leave the code unchanged — `detekt_code_cases`.

## detekt_layer

- The layer enables config validation and output reports and clears validation exclusions — `detekt_layer_activates_and_unfilters_each_picked_rule_under_its_set`.
- Each selected set appears once, active with empty includes and excludes — `detekt_layer_activates_and_unfilters_each_picked_rule_under_its_set`.
- Selected rules are active under their sets without path or annotation filters — `detekt_layer_activates_and_unfilters_each_picked_rule_under_its_set`.
- No selected rule leaves only the validation and report settings — `detekt_layer_activates_and_unfilters_each_picked_rule_under_its_set`.

## detekt_output

- Report bytes replace stdout and console stdout precedes stderr on the error stream — `detekt_output_cases`.
- No report leaves stdout empty and preserves console errors — `detekt_output_cases`.
- A killed process retains its missing code and stderr — `detekt_output_cases`.
- On Windows a report and weighted-issues closing line restore exit 2 from exit 1 — `detekt_code_cases`.

## detekt_raw_chars

- Console characters, not bytes, are subtracted from the total — `detekt_raw_chars_excludes_console_text`.
- Empty console text leaves the total unchanged — `detekt_raw_chars_excludes_console_text`.
- A console longer than the count leaves zero — `detekt_raw_chars_excludes_console_text`.
- An absent count stays absent — `detekt_raw_chars_excludes_console_text`.

## detekt_refusal

- Comma-separated rule and set names accept ASCII letters and internal hyphens even for unlisted names — `detekt_refusal_names_the_first_malformed_part`.
- Digits after an initial ASCII letter are allowed — `detekt_refusal_names_the_first_malformed_part`.
- A nonletter initial character is refused — `detekt_refusal_names_the_first_malformed_part`.
- An empty check or empty part is refused as an empty name — `detekt_refusal_names_the_first_malformed_part`.
- A qualified or space-containing part is refused by name — `detekt_refusal_names_the_first_malformed_part`.

## detekt_rule_list

- The list gives all 214 built-in set and rule pairs in sorted order without metadata lines — `detekt_rule_list_is_every_rule_detekts_sarif_names_sorted`.

## detekt_unlisted

- Exact rule and set names pass alone or together — `detekt_unlisted_names_the_first_part_not_in_the_list`.
- The first unlisted part gives NotListed with its name and the list's release — `detekt_unlisted_names_the_first_part_not_in_the_list`.
- Case mismatches and ALL are not aliases — `detekt_unlisted_names_the_first_part_not_in_the_list`.

## is_kotlin_source

- A final kt extension identifies Kotlin source — `is_kotlin_source_cases`.
- A final kts extension identifies a Kotlin script — `is_kotlin_source_cases`.
- Case variants, longer or different extensions and extensionless names are rejected — `is_kotlin_source_cases`.

## kotlin_files

- Regular Kotlin files under the folder are available to analysis — `magic_number_violation`.
- Git-ignored Kotlin files are omitted — `git_ignored_kotlin_is_not_checked`.
- A folder without qualifying Kotlin files gives an empty list — `no_kotlin_file_precedes_missing_detekt`.
- Repository discovery or tracked or untracked listing errors stop collection — `an_unresolvable_top_is_named_without_an_exit_code`, `source_files_listing_errors`.

## parse_detekt

- Exit 2 returns the selected rule's folder-relative path, position and message — `parse_detekt_reads_the_picked_rules_hits`.
- A set includes findings from its members — `parse_detekt_reads_the_picked_rules_hits`.
- A different rule in the same set does not match — `parse_detekt_reads_the_picked_rules_hits`.
- A clean exit 0 report gives no hits — `parse_detekt_reads_the_picked_rules_hits`.
- An unreadable report on an accepted exit gives a parse error — `parse_detekt_reads_the_picked_rules_hits`.
- Exit 1 and other unexpected exits fail with the code and start of the output — `parse_detekt_reads_the_picked_rules_hits`.
- Exit 3 fails with the invalid config diagnostic — `parse_detekt_reads_the_picked_rules_hits`.
- A signal gives a no-answer error with no exit code — `parse_detekt_reads_the_picked_rules_hits`.

## picked_rules

- An exact rule name selects its set and rule pair — `picked_rules_gives_each_picked_rule_once_in_list_order`.
- A set selects every member including typed rules — `picked_rules_gives_each_picked_rule_once_in_list_order`, `a_set_part_picks_its_rules_that_need_type_resolution_too`.
- Repeated or overlapping selections yield each pair once in list order — `picked_rules_gives_each_picked_rule_once_in_list_order`.
- An unknown name selects nothing — `picked_rules_gives_each_picked_rule_once_in_list_order`.

## typed_rule

- A listed bare rule name requires type resolution — `typed_rule_cases`.
- An untyped rule, set or qualified name does not match — `typed_rule_cases`.

## typed_why

- An untyped rule or set needs no explanation — `typed_why_cases`.
- A typed rule explains the missing classpath — `typed_why_cases`.
- Mixed selections and sets name only the typed members in list order — `typed_why_cases`.

## detekt::unknown_rule

- A missing property matching a selected set and rule returns the trimmed warning — `unknown_rule_cases`.
- Selecting the set also matches the pair — `unknown_rule_cases`.
- Unselected pairs, typos and deeper option paths do not match — `unknown_rule_cases`.
- A dash-prefixed repeat or different warning about the same property does not match — `unknown_rule_cases`.
- When several warnings match only the first is returned — `unknown_rule_cases`.

## above_newest

- A greater major, minor or tested patch is above the newest line by numeric comparison — `above_newest_rows`.
- Line order does not matter and a gap below the numeric maximum is not above it — `above_newest_rows`.
- A matching prefix stays in line regardless of additional numeric parts — `above_newest_rows`.
- An older or shorter version is not above the line — `above_newest_rows`.
- A nonnumeric part anywhere prevents an above result — `above_newest_rows`.
- No lines gives false — `above_newest_rows`.
- Invalid tested lines are skipped and no usable line gives false — `above_newest_rows`.
- A component beyond the unsigned 64-bit range prevents comparison — `above_newest_rows`.

## flow_check

- Entries without flow validation accept even non-table input — `the_flows_check_decides_with_the_check_name_and_the_params`.
- A flow requires a named table and rejects other input as bad params — `the_flows_check_decides_with_the_check_name_and_the_params`.
- The check name and table together determine acceptance, including an empty table — `the_flows_check_decides_with_the_check_name_and_the_params`.
- A flow refusal preserves its parameter and reason — `the_flows_check_decides_with_the_check_name_and_the_params`.

## for_entry

- An entry with no tested lines gives no warning — `older_warning_rows`.
- A version in a tested line or above the newest gives no older warning — `older_warning_rows`.
- A version below or between lines warns with all tested lines in entry order — `older_warning_rows`.
- Short or incomparable versions outside the tested lines also warn — `older_warning_rows`.

## lacks_why

- An absent or nonnumeric installed version gives no missing-feature claim — `lacks_why_rows`.
- The first applicable unmet minimum names the feature and required upgrade — `lacks_why_rows`.
- Unconditional requirements apply even without a rule — `lacks_why_rows`.
- A check-specific minimum is matched against the name the entry's alias hook gives for the check, or the check itself when the hook gives none — `lacks_why_rows`.
- Markdownlint's canonical ID, lowercase ID and named alias use the same minimum — `lacks_why_rows`.
- With no alias hook, a named alias does not match its canonical check's minimum — `lacks_why_rows`.
- A parameter requirement applies only when that key is present — `lacks_why_rows`.
- A config requirement applies only with a rule config — `lacks_why_rows`.
- Equal or newer versions pass, with trailing zero components ignored — `lacks_why_rows`.
- An unreadable minimum version is skipped — `lacks_why_rows`.

## no_alias

- A check gives no alias — `no_alias_returns_none`.

## entry::line_of

- An exact version or one with extra dot-separated components matches the tested line — `line_of_rows`.
- A longer textual prefix within one component is not a match — `line_of_rows`.
- Fewer components or a different tested component give no match — `line_of_rows`.
- If several lines match, the first listed wins — `line_of_rows`.

## newer_warning

- Above the tested major-minor or patch line the warning names both versions and the tested line — `newer_warning_rows`.
- In-line and older versions give no warning — `newer_warning_rows`.
- An engine without tested lines gives no warning — `newer_warning_rows`.
- An incomparable version gives no newer warning — `newer_warning_rows`.

## older_warning

- A version below the engine's tested line warns with engine and tool versions — `older_warning_rows`.
- A short or incomparable version outside the tested line warns — `older_warning_rows`.
- A version on or above the tested line gives no older warning — `older_warning_rows`.
- No tested lines gives no older warning — `older_warning_rows`.

## param_args

- Missing parameters produce no arguments — `no_params_give_no_arguments`, `an_empty_list_with_no_params_gives_no_arguments`.
- Each string joins its flag in item order even when it starts with a dash — `each_item_is_one_argument_joined_to_its_flag_in_order`.
- Arguments follow the declared parameter order — `params_come_out_in_the_lists_order`.
- An empty string list contributes no arguments — `empty_params_allow_nothing`.
- A scalar or a non-string list item fails by parameter name — `a_param_that_is_not_a_list_of_strings_is_bad`.
- Non-table input fails as bad params — `params_that_are_not_a_table_are_bad`.
- An unknown key names the allowed arguments — `an_unlisted_key_is_bad_with_clippys_text`, `an_unlisted_key_names_every_listed_param`.
- An engine taking no parameters refuses any key — `an_empty_list_refuses_any_param_as_taking_no_params`, `a_thresholds_entry_with_both_lists_empty_takes_no_params`.
- The refusal uses an before a vowel-led engine name — `an_unlisted_key_is_bad_with_an_before_a_vowel_led_engine_name`.
- Templates produce no arguments regardless of parameters — `template_gives_no_arguments_whatever_the_params`.
- A flow accepts any table without arguments but rejects a non-table — `a_flow_entry_gives_no_arguments_for_any_table_and_refuses_one_that_is_not`.
- Thresholds produce no ordinary arguments and leave declared argument lists intact — `a_thresholds_entrys_args_become_arguments_and_its_threshold_gives_none`.
- Ruff ignore and per-file ignores are accepted without arguments — `a_thresholds_entrys_args_become_arguments_and_its_threshold_gives_none`.
- Unknown keys list arguments before thresholds and include Ruff's silencer names — `a_key_in_neither_list_is_bad_naming_the_args_then_the_thresholds`.

## entry::param_why

- A bad parameter names the engine, parameter and reason — `a_bad_param_names_the_entry_the_param_and_why`.
- An unknown parameter names the engine and parameter and says unknown — `an_unknown_param_says_unknown`.

## TempDir::drop

- Dropping the folder removes it and its contents — `drop_removes_the_folder_and_its_contents_even_if_already_removed`.
- An already removed folder is tolerated — `drop_removes_the_folder_and_its_contents_even_if_already_removed`.

## TempFile::drop

- Dropping the temporary file removes it — `drop_removes_the_file_even_if_already_removed`.
- An already removed file is tolerated — `drop_removes_the_file_even_if_already_removed`.

## tested_line

- A patch within a tested minor returns the minor line — `tested_line_rows`.
- An exact tested patch returns the full patch line — `tested_line_rows`.
- A different minor, longer minor or different tested patch gives no line — `tested_line_rows`.
- A version shorter than the tested line gives no line — `tested_line_rows`.
- An engine without tested lines gives no match — `tested_line_rows`.

## threshold_of

- An entry without thresholds ignores the parameters — `an_entry_without_thresholds_is_none_whatever_the_params`.
- A non-table fails as bad params — `params_that_are_not_a_table_are_bad`.
- No named threshold gives none even with other parameters — `no_threshold_given_is_none`.
- A matching threshold returns its definition and whole number — `a_threshold_in_range_is_read_with_its_number`, `the_setting_is_given_the_number`.
- One is accepted — `a_threshold_in_range_is_read_with_its_number`.
- The declared maximum is accepted — `a_threshold_in_range_is_read_with_its_number`.
- Zero and negative values fail with the allowed range — `zero_and_past_the_max_are_bad`.
- One above the maximum fails — `zero_and_past_the_max_are_bad`.
- Strings and fractions fail — `a_string_or_a_float_is_bad`.
- Dashes in a check match underscores — `a_dashed_check_matches_an_underscored_threshold_check`.
- A threshold for another check fails and names the required check — `a_threshold_for_another_check_is_bad`.
- A second threshold fails by name — `a_second_threshold_is_bad`.

## too_old_why

- A known version accompanies the engine, check and engine's explanation — `the_why_names_the_engine_its_version_and_the_check_then_the_engines_words`.
- A missing version is identified as unknown — `a_version_not_read_is_unknown`.

## unreadable_warning

- An engine with a version probe warns by name that its findings may differ — `unreadable_warning_rows`.
- An engine without a version probe gives no warning — `unreadable_warning_rows`.

## version_word

- A successful probe returns the first digit-led word, stripping an optional lowercase v — `the_version_word_of_each_engines_output`.
- Leading blank lines are skipped — `blank_lines_before_the_first_line_are_skipped`.
- Later lines cannot supply a missing version — `only_the_first_non_empty_line_is_read`.
- Trailing commas and closing parentheses are stripped but an opening parenthesis prevents a match — `a_trailing_comma_or_parenthesis_is_trimmed`.
- Empty output or no digit-led word gives no version — `output_with_no_digit_word_gives_none`.
- A nonzero exit gives no version — `a_probe_that_did_not_exit_0_gives_none`.
- A signal gives no version — `a_probe_that_did_not_exit_0_gives_none`.

## whole_in

- A whole number inside the range is returned unchanged — `whole_in_reads_a_whole_number_in_range_and_refuses_the_rest`.
- The minimum is accepted — `whole_in_reads_a_whole_number_in_range_and_refuses_the_rest`.
- The maximum is accepted — `whole_in_reads_a_whole_number_in_range_and_refuses_the_rest`.
- One below the minimum and negative values fail by name with the range — `whole_in_reads_a_whole_number_in_range_and_refuses_the_rest`.
- One above the maximum fails with the range — `whole_in_reads_a_whole_number_in_range_and_refuses_the_rest`.
- An integer beyond the unsigned 32-bit range fails rather than wrapping — `whole_in_reads_a_whole_number_in_range_and_refuses_the_rest`.
- Fractions and numeric strings are refused — `whole_in_reads_a_whole_number_in_range_and_refuses_the_rest`.
- A missing key fails with the same named range error — `whole_in_refuses_a_missing_key_the_same_way`.

## eslint_answered

- Counts characters in the raw JSON of messages whose rule ID matches a requested check — `eslint_answered_records`.
- Includes suppressed messages and counts a Unicode character once — `eslint_answered_records`.
- Unrequested rule IDs contribute nothing — `eslint_answered_records`.
- A missing or null rule ID contributes nothing and does not stop counting — `eslint_answered_records`.
- An unreadable file list gives zero — `eslint_answered_records`.
- An unreadable message stops the count at the preceding message — `eslint_answered_records`.

## eslint_reads

- Includes the rule folder's readable `eslint-suppressions.json` — `eslint_reads_lists_applicable_configs`.
- An explicit config replaces discovery — `eslint_reads_lists_applicable_configs`.
- An unreadable explicit config fails the reads list and does not restore discovery — `eslint_reads_lists_applicable_configs`.
- Otherwise each file directory contributes its nearest ancestor or local config, even above the repository — `eslint_reads_lists_applicable_configs`.
- In one directory `eslint.config.js` wins over `eslint.config.cts` — `eslint_reads_lists_applicable_configs`.
- The full suffix preference is js, mjs, cjs, ts, mts, cts — `eslint_reads_lists_applicable_configs`.
- Returns distinct paths in sorted order — `eslint_reads_lists_applicable_configs`.
- No settings found gives an empty list — `eslint_reads_lists_applicable_configs`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `eslint_reads_lists_applicable_configs`.
- An unreadable explicit config two or more folders deep names the file in its why with one separator per OS — `eslint_reads_explicit_config_nested_unreadable`.
- An unreadable discovered eslint.config.js two or more folders below the rule folder names the file in its why with one separator per OS — `eslint_reads_discovered_config_nested_unreadable`.

## eslint_refusal

- Accepts core and plugin IDs with an optional leading `@` — `eslint_refusal_refuses_what_is_not_a_rule_id`.
- Refuses an empty ID or `@` alone — `eslint_refusal_refuses_what_is_not_a_rule_id`.
- Refuses a later `@` or characters outside ASCII letters, digits and `-_./` — `eslint_refusal_refuses_what_is_not_a_rule_id`.

## eslint_unknown

- Returns the trimmed missing-rule diagnostic naming the quoted check — `eslint_unknown_finds_the_line_naming_the_check`.
- Recognizes both CLI and raw missing-plugin diagnostics — `eslint_unknown_finds_the_line_naming_the_check`.
- Another rule, a prefix match or an unrelated error gives no diagnostic — `eslint_unknown_finds_the_line_naming_the_check`.
- The first matching stderr line wins when several match — `eslint_unknown_finds_the_line_naming_the_check`.

## eslint_version

- Exit zero gives the first nonblank stdout line trimmed and stripped of one optional leading `v` — `eslint_version_reads_the_first_line_without_its_v`.
- Empty output or a version not starting with an ASCII digit gives no version — `eslint_version_reads_the_first_line_without_its_v`.
- A nonzero exit gives no version — `eslint_version_reads_the_first_line_without_its_v`.
- An absent exit code gives no version — `eslint_version_reads_the_first_line_without_its_v`.

## is_eslint_file

- Accepts js, mjs, cjs and jsx extensions — `is_eslint_file_cases`.
- Accepts ts, mts, cts and tsx extensions — `is_eslint_file_cases`.
- Rejects other extensions — `is_eslint_file_cases`.
- Rejects missing, non-UTF-8 or differently cased extensions — `is_eslint_file_cases`.

## linted_files

- Returns in-folder paths relative to the folder in output order — `linted_files_lists_the_files_in_the_folder_or_none`.
- Omits outside files — `linted_files_lists_the_files_in_the_folder_or_none`.
- Omits entries with a missing or non-string `filePath` — `linted_files_lists_the_files_in_the_folder_or_none`.
- An empty array gives an empty list — `linted_files_lists_the_files_in_the_folder_or_none`.
- Output that cannot be read as a JSON array gives no list — `linted_files_lists_the_files_in_the_folder_or_none`.

## parse_eslint

- Keeps only the checked rule's messages in output order with relative path, position and text, including on exit one — `parse_eslint_reads_the_checks_messages_or_fails`.
- A bulk suppression does not hide a finding — `parse_eslint_reads_the_checks_messages_or_fails`.
- Within each file ordinary messages precede suppressed ones — `parse_eslint_reads_the_checks_messages_or_fails`.
- Missing line or column stays absent — `parse_eslint_reads_the_checks_messages_or_fails`.
- Outside files contribute no hits — `parse_eslint_reads_the_checks_messages_or_fails`.
- An empty file array gives no hits — `parse_eslint_reads_the_checks_messages_or_fails`.
- A fatal message fails the whole answer regardless of rule, naming the relative file or original outside path — `parse_eslint_reads_the_checks_messages_or_fails`.
- The first fatal message wins even when suppressed — `parse_eslint_reads_the_checks_messages_or_fails`.
- Malformed findings fail with an excerpt of the output — `parse_eslint_reads_the_checks_messages_or_fails`.

## run_eslint

- Returns findings even without a git listing — `eslint_rule_reports_findings_suppressions_errors_and_absence`.
- A git-ignored hit is omitted without treating the other linted files as absent — `eslint_rule_reports_findings_suppressions_errors_and_absence`.
- Distinguishes clean files from no linted files — `eslint_rule_reports_findings_suppressions_errors_and_absence`.
- Reports unknown rules, invalid parameters and lint failures instead of clean results — `eslint_rule_reports_findings_suppressions_errors_and_absence`.
- A failed repository listing stops the run — `run_eslint_stops_on_listing_failure`.

## run_eslint_with

- Named paths run in batches and hits come back in batch order — `run_eslint_with_settles_hits_listing_and_stops`.
- Listing failure stops before ESLint runs and preserves the error — `run_eslint_with_settles_hits_listing_and_stops`.
- Unsupported parameters fail without running or recording output — `run_eslint_with_settles_hits_listing_and_stops`.
- Enables the check at error level after any config and before the folder or named operands — `run_eslint_with_settles_hits_listing_and_stops`.
- Without a listing all linted files are eligible — `run_eslint_with_settles_hits_listing_and_stops`.
- With a listing only listed hits survive — `run_eslint_with_settles_hits_listing_and_stops`.
- No linted file, no listed linted file or none in scope gives NoFiles — `run_eslint_with_settles_hits_listing_and_stops`.
- A fatal parse diagnostic replaces incidental stderr and retains the exit code — `run_eslint_with_settles_hits_listing_and_stops`.
- A missing rule remains an unknown check — `run_eslint_with_settles_hits_listing_and_stops`.
- Without a JSON file array the original run failure stands — `eslint_rule_reports_findings_suppressions_errors_and_absence`.
- A launch error passes through without a file check — `run_eslint_with_settles_hits_listing_and_stops`.

## change_adds_hit

- Files outside the changed globs or rule scope give no hits — `change_adds_hit_reports_each_missing_pattern_in_scope`.
- A match anywhere in the added lines satisfies that pattern only — `change_adds_hit_reports_each_missing_pattern_in_scope`.
- A missing pattern gives a hit at the first added line without a column — `change_adds_hit_reports_each_missing_pattern_in_scope`.
- No added lines leaves the hit unnumbered — `change_adds_hit_reports_each_missing_pattern_in_scope`.
- Multiple missing patterns give separate hits in file then pattern order — `change_adds_hit_reports_each_missing_pattern_in_scope`.

## changed_files

- Includes added, copied, modified, type-changed and deleted paths — `lists_every_changed_file_under_the_folder`.
- A rename includes the destination and the old path only if gone — `lists_every_changed_file_under_the_folder`.
- Includes untracked files relative to the folder and drops those outside — `lists_every_changed_file_under_the_folder`.
- Sorts all paths together and removes duplicates — `lists_every_changed_file_under_the_folder`.
- Each changed path carries its change kind; a gone rename source and untracked files carry none — `lists_every_changed_file_under_the_folder`.

## co_change_hit

- Any companion change satisfies the rule even outside scope — `co_change_hit_finds_a_change_that_missed_its_with_files`.
- No in-scope trigger gives no hit — `co_change_hit_finds_a_change_that_missed_its_with_files`.
- Without a companion the first trigger carries one hit at its optional line with no column — `co_change_hit_finds_a_change_that_missed_its_with_files`.
- Multiple triggers add the remaining count and all companion globs appear in order — `co_change_hit_finds_a_change_that_missed_its_with_files`.

## count_change

- Sums half-open added ranges as test for matching paths and code otherwise, including untracked files — `counts_a_change`.
- Ignores out-of-scope files — `counts_a_change`.
- No test additions leaves no top file — `counts_a_change`.
- Chooses the largest test contribution and its smallest range start — `counts_a_change`.
- Equal contributions favor the smaller path — `counts_a_change`.
- Empty or reversed ranges contribute zero lines — `counts_a_change`.
- A file's range sum and the test and code totals saturate at `u32::MAX` — `counts_a_change`.

## first_added_lines

- Records the first adding hunk's start under the new path, including edited renames — `reads_each_files_first_added_line_from_gits_patch`.
- Deletions, pure renames and binary-only changes contribute no line — `reads_each_files_first_added_line_from_gits_patch`.
- Empty input gives an empty map — `reads_hand_written_patches`.
- Omitted counts mean one and a zero new count leaves the next adding hunk eligible — `reads_hand_written_patches`.
- Header-like added text stays in the body and no-newline markers consume no body count — `reads_each_files_first_added_line_from_gits_patch`, `reads_hand_written_patches`.
- Preserves spaces and decodes quoted letter escapes and octal UTF-8 — `reads_each_files_first_added_line_from_gits_patch`, `reads_hand_written_patches`.
- Rejects an invalid destination prefix, broken quoting, unknown escape or invalid UTF-8 — `reads_hand_written_patches`.
- Rejects malformed hunk headers and signed or nonnumeric fields — `reads_hand_written_patches`.
- Rejects a hunk number or combined body count above the unsigned 32-bit maximum — `reads_hand_written_patches`.
- Rejects a truncated body or an empty line before the body is complete — `reads_hand_written_patches`.

## git_params

- test_ratio accepts only max_ratio, floor and test_paths and rejects invalid limits — `each_check_reads_only_its_own_params`.
- co_change requires valid changed and with glob lists — `each_check_reads_only_its_own_params`, `a_bad_glob_is_bad_with_its_text`.
- change_adds accepts changed and adds and rejects missing adds — `each_check_reads_only_its_own_params`.
- line_refs requires valid extensions — `each_check_reads_only_its_own_params`.
- The first unexpected key fails before required values are checked — `each_check_reads_only_its_own_params`.
- Other checks impose no parameter restrictions — `each_check_reads_only_its_own_params`.

## git_reads

- System config comes first from GIT_CONFIG_SYSTEM or `/etc/gitconfig` — `git_reads_cases`.
- GIT_CONFIG_NOSYSTEM set to `1`, `true`, `yes` or `on` skips system config — `git_reads_cases`.
- GIT_CONFIG_GLOBAL replaces user defaults — `git_reads_cases`.
- XDG_CONFIG_HOME selects the user git config directory — `git_reads_cases`.
- Without XDG_CONFIG_HOME the home `.config/git/config` precedes `.gitconfig` — `git_reads_cases`.
- On Windows the listed config path renders with one separator per part (a name joined with '/' fails): the home `.config/git/config` (git_reads.rs:19-20); Windows only — `git_reads_cases`.
- An empty XDG_CONFIG_HOME also falls back to home; absent home omits home-derived paths — `git_reads_cases`.
- The repository's `.git/config` follows user settings and absent files are omitted — `git_reads_cases`.
- A `.git` file starting with `gitdir: ` redirects the repository directory relative to the top — `git_reads_cases`.
- A readable `commondir` redirects config to the shared directory relative to the git directory — `git_reads_cases`.
- A config the engine would read that is there but unreadable fails the reads list — `git_reads_cases`.
- An unreadable GIT_CONFIG_GLOBAL written with '/' two folders deep names the file in its why with one separator per OS — `git_reads_global_nested_unreadable`.

## git_refusal

- Accepts test_ratio, co_change, line_refs and change_adds — `only_implemented_checks_are_not_refused`.
- Refuses empty, hyphenated and unknown names and lists the supported checks — `only_implemented_checks_are_not_refused`.

## line_refs_files_of

- Orders citations by path then line — `line_refs_files_of_orders_citations_by_path_then_line`.
- No targets gives no counts — `line_refs_files_of_orders_citations_by_path_then_line`.
- Returns counts in target order with zero for a target without matches — `line_refs_of_searches_kept_files_and_counts_extension_targets`.
- A text target's highest line number counts even without a final newline — `line_counts_come_from_ripgrep`.
- A binary target has no line count rather than zero — `binary_files_are_skipped`.
- A target binary in one batch keeps no line count when a later batch matches it — `line_refs_files_of_keeps_binary_across_batches`.

## line_refs_hit

- No candidate reports the missing path before checking line numbers — `reports_the_first_reason_at_the_citation`.
- A first line of zero is invalid — `reports_the_first_reason_at_the_citation`.
- An end before the start reports a backwards range — `reports_the_first_reason_at_the_citation`.
- A single line or range ending at or before any candidate's last line passes — `reports_the_first_reason_at_the_citation`.
- Past one file's end the hit names the file and length at the citing line — `reports_the_first_reason_at_the_citation`.
- Past every possible end the hit gives the number of candidates — `reports_the_first_reason_at_the_citation`.

## line_refs_in

- Keeps references in order with original spelling but without leading delimiters — `reads_every_reference_in_order_as_written`.
- Reads leading zeros numerically and preserves zero and backwards ranges for validation — `reads_every_reference_in_order_as_written`.
- A missing end after a dash leaves a single line — `reads_every_reference_in_order_as_written`.
- Either overflowing endpoint becomes the unsigned 64-bit maximum — `reads_every_reference_in_order_as_written`.
- No matching reference gives an empty list — `reads_every_reference_in_order_as_written`.

## line_refs_listed

- Returns listed files in path order — `line_refs_listed_states`.
- A repository error survives with or without a `.git` directory — `line_refs_listed_states`.
- A failed index listing remains a failure — `git_failure_wins_when_ripgrep_is_absent`.

## line_refs_pattern

- Treats extensions literally and case-sensitively, including dots and plus signs — `extensions_are_literal_and_case_sensitive`.
- Matches a path at line start or after a non-path character, keeping slashes and plus signs — `reads_every_reference_in_order_as_written`.
- Requires a listed extension, colon and decimal line number — `reads_every_reference_in_order_as_written`.
- Accepts an optional decimal range end; a bare dash stays outside the match — `reads_every_reference_in_order_as_written`.

## line_refs_resolve

- Explicit `./` and `../` paths resolve only from the citing directory — `resolves_in_precedence_order_without_leaving_the_folder`.
- Folds empty and dot components and parent steps but rejects escape above the root — `resolves_in_precedence_order_without_leaving_the_folder`.
- Other slash paths prefer the root match, then the citing directory — `resolves_in_precedence_order_without_leaving_the_folder`.
- Bare names and remaining slash paths collect all whole-component suffix matches sorted and unique — `resolves_in_precedence_order_without_leaving_the_folder`.
- A missing path or partial filename gives no candidates — `resolves_in_precedence_order_without_leaving_the_folder`.

## ratio_hit

- Below the floor even an excessive ratio gives no hit — `reports_a_change_over_the_ratio`.
- At the floor or with floor zero an excessive ratio qualifies — `reports_a_change_over_the_ratio`.
- A ratio below or exactly at the declared decimal limit passes — `reports_a_change_over_the_ratio`.
- Compares before rounding and reports at the top test line with the ratio rounded half up to tenths — `reports_a_change_over_the_ratio`.
- Positive test additions with zero code report a test-only change when the floor is met — `reports_a_change_over_the_ratio`.
- Zero additions or no top test file gives no hit — `reports_a_change_over_the_ratio`.

## read_change_adds

- Requires changed globs before adds — `read_change_adds_checks_changed_then_compiles_patterns_in_order`.
- Invalid changed globs fail before pattern validation — `read_change_adds_checks_changed_then_compiles_patterns_in_order`.
- Missing adds is a required-parameter error — `read_change_adds_checks_changed_then_compiles_patterns_in_order`.
- Empty or mixed-type pattern lists fail — `read_change_adds_checks_changed_then_compiles_patterns_in_order`.
- A non-list adds value fails — `read_change_adds_checks_changed_then_compiles_patterns_in_order`.
- Valid patterns retain order — `read_change_adds_checks_changed_then_compiles_patterns_in_order`.
- An invalid regular expression fails the whole list — `read_change_adds_checks_changed_then_compiles_patterns_in_order`.

## read_co_change

- Builds independent changed and with scopes, retains companion spellings and ignores unrelated keys — `good_params_are_read`.
- Missing changed takes precedence over missing with — `a_missing_or_wrong_param_is_bad`.
- Empty, non-list or mixed-type globs fail under their parameter name — `a_missing_or_wrong_param_is_bad`.
- A malformed glob reports its text — `a_bad_glob_is_bad_with_its_text`.

## read_globs

- Preserves one or more globs in order and matches literal text case-sensitively — `a_glob_list_is_read_compiled_or_bad`.
- Ignores other keys but requires the named parameter — `a_glob_list_is_read_compiled_or_bad`.
- Rejects empty lists, non-lists and non-string entries — `a_glob_list_is_read_compiled_or_bad`.
- A bad glob fails the list with its text and parameter name — `a_glob_that_does_not_compile_is_bad_with_its_text`.

## read_line_refs

- Requires extensions — `validates_list_shape_before_extensions_in_order`.
- Rejects non-lists, empty lists and non-string items before checking individual strings — `validates_list_shape_before_extensions_in_order`.
- Keeps ASCII letters, digits, underscores, pluses, hyphens and interior dots in input order — `validates_list_shape_before_extensions_in_order`.
- Rejects an empty extension in list order — `validates_list_shape_before_extensions_in_order`.
- Reports the first forbidden character before checking edge dots — `validates_list_shape_before_extensions_in_order`.
- Rejects leading and trailing dots — `validates_list_shape_before_extensions_in_order`.

## read_test_ratio

- Requires max_ratio, floor and test_paths in that order — `a_missing_or_wrong_param_is_bad`.
- Accepts numeric ratios from 0.1 through 100 inclusive — `good_params_are_read`.
- Rejects lower, higher or nonnumeric ratios — `a_missing_or_wrong_param_is_bad`.
- Accepts whole floors from zero through 100000 inclusive — `good_params_are_read`.
- Rejects negative, excessive and fractional floors — `a_missing_or_wrong_param_is_bad`.
- Valid test globs classify paths and unrelated keys are ignored — `good_params_are_read`.
- Empty, non-list or non-string test paths fail — `a_missing_or_wrong_param_is_bad`.
- A malformed test glob reports its text — `a_bad_glob_is_bad_with_its_text`.

## rule_params

- Preserves names, lists and numeric values in one JSON object — `a_params_table_becomes_one_json_object`.
- An empty table gives an empty object — `a_params_table_becomes_one_json_object`.

## run_change_adds_with

- Missing or malformed patterns fail before requiring a base or reading changes — `run_change_adds_with_validates_before_reading_and_filters_paths`.
- Valid parameters without a base give NotAvailable — `run_git_runs_each_check_by_its_own_flow`.
- A bad base propagates the change error — `a_base_that_names_no_revision_fails`.
- A changed document adding the required line passes — `changed_document_with_added_version_is_clean`.
- Missing additions report tracked and untracked documents — `changed_document_without_added_version_is_reported`, `untracked_document_without_version_is_reported`.
- Only in-scope changed-glob matches need their added lines read — `run_change_adds_with_validates_before_reading_and_filters_paths`.
- Each file listed as having no added lines that lies under the run's paths (every one, with no paths) gives one uncertain entry with the why `git gave this changed file no added lines (a .gitattributes -diff, binary or diff= driver, only removed lines, or a rename or mode change alone), so the change check saw none in it`; a file outside the paths, no base or a param error gives none — `run_change_adds_with_carries_uncertainty`.

## run_co_change_with

- Bad parameters fail without an exit code before reading changes — `a_param_the_flow_cannot_read_fails_before_the_change_is_read`.
- Valid parameters without a base give NotAvailable — `run_git_runs_each_check_by_its_own_flow`.
- An invalid base returns the change error — `a_base_that_names_no_revision_fails`.
- Unreadable untracked files outside the trigger selection are skipped — `unreadable_untracked_files_the_rule_does_not_keep_are_skipped`.
- Missing companions give one hit at the first trigger — `a_without_b_is_reported_on_the_first_file`.
- A companion change gives no hits — `a_with_b_is_clean`.

## run_git

- co_change checks for companion changes — `a_without_b_is_reported_on_the_first_file`.
- change_adds checks required additions — `changed_document_without_added_version_is_reported`.
- line_refs checks document citations — `document_line_references`.
- test_ratio compares added test and code lines — `over_ratio_counts_untracked`.
- Each check reports its own parameter errors — `run_git_runs_each_check_by_its_own_flow`.
- Any other name reaching this function takes the test_ratio path — `run_git_runs_each_check_by_its_own_flow`.

## run_git_with

- Invalid limits or paths fail without an exit code before reading changes — `a_param_the_flow_cannot_read_fails_before_the_change_is_read`.
- No base gives NotAvailable — `without_base_is_not_available`.
- An invalid base returns the change error — `a_base_that_names_no_revision_fails`.
- Unreadable untracked files outside scope do not prevent counting — `unreadable_untracked_file_outside_scope_is_skipped`.
- Excess test additions including untracked lines give one hit — `over_ratio_counts_untracked`.
- Below the floor gives no hits — `under_floor_is_clean`.

## run_line_refs_with

- Invalid extensions fail before the base check — `run_line_refs_with_checks_params_and_base_before_reading`.
- A marked rule without a base is unavailable before listing — `run_line_refs_with_checks_params_and_base_before_reading`.
- Listing failure takes precedence over missing ripgrep — `run_line_refs_with_checks_params_and_base_before_reading`.
- Missing ripgrep after a successful listing gives NotAvailable — `ripgrep_absent_is_not_available`.
- A citation search or target count failure stops the run — `run_line_refs_with_checks_params_and_base_before_reading`.
- A failed base comparison stops a marked rule — `run_line_refs_with_checks_params_and_base_before_reading`.
- Only marked rules restrict citations to added lines — `a_base_narrows_only_a_rule_marked_only_with_base`.
- Checks only matched fragments and reports multiple bad citations in order — `run_line_refs_with_checks_params_and_base_before_reading`.
- A citation reaching the last line passes; one beyond it produces a hit — `document_line_references`.
- A citation with any binary candidate is skipped — `binary_files_are_skipped`.

## allowlist_key

- Recognizes singular and plural allowlist segments in any ASCII case, retaining spelling — `allowlist_key_finds_the_first_allowlist_key`.
- Splits dotted keys and stops the path at the allowlist segment — `allowlist_key_finds_the_first_allowlist_key`.
- Nested tables and arrays retain their path and zero-based indices — `allowlist_key_finds_the_first_allowlist_key`.
- Masks unfamiliar ancestor keys as `<key>` — `allowlist_key_finds_the_first_allowlist_key`.
- Empty tables, unrelated keys and mentions inside values give no match — `allowlist_key_finds_the_first_allowlist_key`.
- When several declarations match only the first path is returned — `allowlist_key_finds_the_first_allowlist_key`.

## config_text

- A file gives its text; a path that is not there gives nothing — `config_text_cases`.
- A folder, or any read error other than not found, gives the error's text — `config_text_cases`.
- Bytes that are not UTF-8 give `not UTF-8 text`, so a lossy read never changes a key — `config_text_cases`.

## config_why

- Invalid TOML fails by filename without quoting config text — `config_why_says_why_or_gives_the_extend_paths`.
- A global or rule allowlist fails with its key path — `config_why_says_why_or_gives_the_extend_paths`.
- Reads string extend paths from tables, inline tables and dotted keys regardless of ASCII case — `config_why_says_why_or_gives_the_extend_paths`.
- Keeps all case variants in table order — `config_why_says_why_or_gives_the_extend_paths`.
- Empty config, missing paths and non-string paths yield no extensions — `config_why_says_why_or_gives_the_extend_paths`.

## error_lines

- Keeps trimmed ERR and FTL text after one- or two-digit hours, two-digit minutes and AM or PM — `error_lines_keeps_only_err_and_ftl_text`.
- Removes ANSI coloring before matching and joins retained lines with newlines — `error_lines_keeps_only_err_and_ftl_text`.
- Drops other levels, untimed errors and verbose finding blocks — `error_lines_keeps_only_err_and_ftl_text`.
- Empty input gives empty output — `error_lines_keeps_only_err_and_ftl_text`.
- Invalid UTF-8 in retained text becomes replacement characters — `error_lines_keeps_only_err_and_ftl_text`.

## extend_chain

- Starts at the explicit config or the rule folder's `.gitleaks.toml` — `gitleaks_reads_cases`.
- Follows extension paths relative to the rule folder — `extend_chain_stops_on_repeated_missing_or_rejected_configs`.
- Has no depth bound; skips missing and repeated paths so a cycle (a extends b, b extends a) ends at [a, b] — `extend_chain_stops_on_repeated_missing_or_rejected_configs`.
- Joins every extend name onto the rule folder, so a config that extends itself through `..` ends after its second spelling — `extend_chain_ends_an_aliased_cycle`.
- A rejected config appears with its reason — `extend_chain_stops_on_repeated_missing_or_rejected_configs`.
- A config that is there but cannot be read appears with a why naming it and the read error, and ends the chain — `extend_chain_stops_at_an_unreadable_member`.
- Visits siblings before descendants and discards pending paths at the first rejection — `extend_chain_stops_on_repeated_missing_or_rejected_configs`.

## gitleaks_reads

- Lists the folder config unless an explicit config replaces it — `gitleaks_reads_cases`.
- Includes every extended file, four configs deep — `gitleaks_reads_cases`.
- Includes the folder's `.gitleaksignore` when it is a file that reads as text; not when it is absent or a folder — `gitleaks_reads_cases`, `gitleaks_reads_lists_what_it_cannot_read`.
- A `.gitleaks.toml` that is a folder fails the reads list — `gitleaks_reads_lists_what_it_cannot_read`.
- An unreadable chain member or `.gitleaksignore` (a pipe included) fails the reads list — `gitleaks_reads_lists_what_it_cannot_read`.
- A chain member whose bytes are not UTF-8 fails the reads list — `gitleaks_reads_lists_what_it_cannot_read`.
- Settings only above or below the folder contribute nothing — `gitleaks_reads_cases`.
- A rejected config fails the reads list before the ignore file is read — `gitleaks_reads_lists_what_it_cannot_read`.

## gitleaks_refusal

- Accepts built-in and custom IDs alone or comma-separated — `gitleaks_refusal_refuses_an_empty_part_and_all`.
- Refuses an empty check or empty part — `gitleaks_refusal_refuses_an_empty_part_and_all`.
- Refuses `ALL` alone or in a list — `gitleaks_refusal_refuses_an_empty_part_and_all`.

## gitleaks_sources

- Keeps independent files and folders in input order — `gitleaks_sources_cases`.
- Keeps only the first copy of an equal path — `gitleaks_sources_cases`.
- Omits descendants even when the covering path comes later — `gitleaks_sources_cases`.
- A shared name prefix alone does not imply containment — `gitleaks_sources_cases`.

## ignore_listed

- Any trimmed non-comment entry counts, including an indented entry — `ignore_listed_is_true_for_an_entry`.
- Empty input, whitespace and indented or plain hash comments alone do not count — `ignore_listed_is_true_for_an_entry`.

## ignore_text

- A file gives its text; bytes that are not UTF-8 give `FileError::NotText` — `ignore_text_cases`.
- A path that is not there, a path under a file, a dangling link, a folder or a link to a folder gives nothing — `ignore_text_cases`.
- A pipe, or a link to one, gives the error `not a regular file` — `ignore_text_cases`. A socket or a device, or a link to one, takes the same arm (`ignore_text.rs:8`) with no row, since `FakeFiles` makes only a pipe.
- A failed read of the file or of its information gives that `FileError` — `ignore_text_cases`.

## parse_gitleaks

- Matching SARIF results retain path, line and column but replace message and snippet with fixed safe text — `parse_gitleaks_reads_hits_without_gitleaks_text`.
- Clean logs and other rule IDs give no hits — `parse_gitleaks_reads_hits_without_gitleaks_text`.
- Invalid SARIF fails without echoing stdout — `parse_gitleaks_reads_hits_without_gitleaks_text`.
- An outside result fails with the URI and folder, not the secret — `parse_gitleaks_reads_hits_without_gitleaks_text`.

## run_gitleaks

- Invalid configs, allowlists and ignore entries fail instead of hiding findings — `gitleaks_rule_reports_secret_clean_unknown_and_absence`.
- No selected paths scans the folder — `run_gitleaks_scans_each_path_given_and_sums_the_count`.
- Nested ignore settings force a folder scan — `settings_held_cases`.
- A narrowed run without an explicit config gets `--config=.gitleaks.toml` when the folder's `.gitleaks.toml` is a file or a link to one, but not when it is absent or a dangling link; a folder there, or a failed read of it, fails the rule before gitleaks runs — `gitleaks_narrow_uses_folder_custom_rule`, `run_gitleaks_scans_each_path_given_and_sums_the_count`, `config_held_cases`, `suppression_why_refuses_an_unreadable_folder_config`.
- An explicit config takes precedence over the folder config when narrowing — `run_gitleaks_scans_each_path_given_and_sums_the_count`.
- Scans each selected source as an operand even when its name starts with a dash — `run_gitleaks_scans_each_path_given_and_sums_the_count`.
- Removes both GITLEAKS_CONFIG and GITLEAKS_CONFIG_TOML — `run_gitleaks_keeps_the_config_cuts_stderr_and_counts_raw`.
- Combines findings and sums raw character counts across runs — `run_gitleaks_scans_each_path_given_and_sums_the_count`.
- Counts both streams before filtering stderr and keeps failure text without verbose findings — `run_gitleaks_keeps_the_config_cuts_stderr_and_counts_raw`.
- An unknown rule stops later scans — `run_gitleaks_scans_each_path_given_and_sums_the_count`.
- A later launch failure returns the error but preserves earlier output counts — `run_gitleaks_scans_each_path_given_and_sums_the_count`.

## suppression_why

- Malformed TOML or an allowlist in the primary or extended config gives a refusal — `gitleaks_rule_reports_secret_clean_unknown_and_absence`.
- Checks every config in the extend chain, with no depth bound: an allowlist in the fourth config is refused — `suppression_why_cases`.
- A config in the extend chain that is there but cannot be read gives a refusal naming the file and the read error — `suppression_why_refuses_an_unreadable_chain_member`.
- A config in the extend chain whose bytes are not UTF-8 gives the same refusal, its error `not UTF-8 text` — `suppression_why_refuses_a_non_utf8_chain_member`.
- A config in the extend chain that is not there gives no refusal — `suppression_why_ignores_an_absent_chain_member`.
- The first config refusal takes precedence over ignore entries — `suppression_why_cases`.
- An entry in the folder's `.gitleaksignore` gives a refusal — `gitleaks_rule_reports_secret_clean_unknown_and_absence`.
- A `.gitleaksignore` that cannot be read, or is not UTF-8 text, gives a refusal naming it and the error — `suppression_why_refuses_an_unreadable_ignore_file`.
- A `.gitleaksignore` in the rule's folder that is a file and cannot be read gives a refusal naming the read error — `suppression_why_refuses_an_unreadable_ignore_file`.
- A `.gitleaksignore` in the rule's folder that `ignore_text` refuses as `not a regular file` (a pipe here) gives the same refusal, its error `not a regular file` — `suppression_why_refuses_an_unreadable_ignore_file`.
- A `.gitleaksignore` in the rule's folder whose read an ACL entry denies fails the rule with that refusal, and gitleaks does not run — `a_gitleaksignore_denied_read_by_an_acl_fails_the_rule_before_gitleaks_runs` (Windows only: it denies read with an `icacls` ACL entry, which macOS and Linux lack, `tests/gitleaks_windows.rs:2`).
- A `.gitleaksignore` that is absent, a folder or a dangling link gives no refusal — `suppression_why_ignores_an_ignore_file_gitleaks_skips`.
- Without suppressions a custom rule is allowed — `gitleaks_rule_reports_secret_clean_unknown_and_absence`.

## unknown_rule_id

- Recognizes an exact missing-rule line for the check or any comma part — `unknown_rule_id_is_gitleaks_words_about_a_part_of_the_check`.
- Other IDs and prefix matches in either direction do not count — `unknown_rule_id_is_gitleaks_words_about_a_part_of_the_check`.
- Only the first matching line is returned and extra surrounding text prevents a match — `unknown_rule_id_is_gitleaks_words_about_a_part_of_the_check`.

## go_patterns

- No selected paths gives no patterns — `go_patterns_cases`.
- A top-level Go file selects `.` — `go_patterns_cases`.
- A nested Go file selects its containing package only — `go_patterns_cases`.
- A directory selects its package tree recursively — `go_patterns_cases`.
- Non-Go files and trees without Go files contribute nothing — `go_patterns_cases`.
- Emits distinct packages in first-seen order — `go_patterns_cases`.

## GOLANGCI_LINT

- A config's `run.tests: false`, `issues.new*`, `issues.max-issues-per-linter` and `issues.max-same-issues` hide no finding: the command line overrides them — `golangci_lint_reports_findings_and_unavailable_or_failed_runs`.
- The command line overrides `issues.uniq-by-line` so findings on the same line remain visible — `golangci_lint_reports_findings_and_unavailable_or_failed_runs`.

## golangci_lint_reads

- An explicit config disables discovery — `golangci_lint_reads_cases`.
- Searches from the rule folder upward, not from individual source directories — `golangci_lint_reads_cases`.
- The nearest config wins and home is the last fallback — `golangci_lint_reads_cases`.
- In one folder `.golangci.json` beats `.golangci.yml` — `golangci_lint_reads_cases`.
- The full same-folder preference is json, toml, yaml, yml — `golangci_lint_reads_cases`.
- No candidate gives an empty list — `golangci_lint_reads_cases`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `golangci_lint_reads_cases`.
- An unreadable config under a relative HOME written with '/' two folders deep names the file in its why with one separator per OS — `golangci_lint_reads_home_nested_unreadable`.

## config_silencer_why

- Looks up `linters.settings` paths in `LINTER_SILENCER_KEYS` only for linters named in the comma-separated check: `gocritic.disabled-checks` is not refused for staticcheck, and `govet.disable` is refused for `staticcheck,govet` — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Refuses each setting in `LINTER_SILENCER_KEYS` at a value that leaves out what the linter's default reports, and accepts it at the default or at a value that leaves nothing out; each key has its own row — `each_listed_setting_is_refused_only_past_its_default`.
- Refuses a threshold past the linter's default in the direction that reports less: above it or below zero for `funlen.lines` and `funlen.statements`, above it for `lll.line-length` and `gocritic.settings.hugeParam.sizeThreshold`, below it for `maintidx.under`, `goconst.max`, `lll.tab-width` and `varnamelen.min-name-length`; the default itself is accepted — `each_listed_setting_is_refused_only_past_its_default`.
- Refuses a list that exempts code once it names anything outside the linter's default: any entry for `exhaustruct.allow-empty-rx`, `exhaustruct_v5.allow-empty-patterns`, `staticcheck.dot-import-whitelist`, `unqueryvet.allow`, `unqueryvet.allowed-patterns` and `wsl.allow-cuddle-with-rhs`, an entry besides `anon`, `error`, `empty` and `stdlib` for `ireturn.allow`, and one besides `main` for `testpackage.allow-packages`; the default list itself is accepted — `each_listed_setting_is_refused_only_past_its_default`.
- Refuses `gosec.config.global.#nosec` and `testpackage.skip-regexp` at any text but the linter's default (`#nosec`, `(export|internal)_test\.go`), empty text included, since what a tag or pattern leaves out depends on the code it is matched against — `each_listed_setting_is_refused_only_past_its_default`.
- Refuses `wrapcheck.extra-ignore-sigs`, `wrapcheck.ignore-interface-regexps` and `wrapcheck.ignore-sig-regexps` at any entry, an entry `''` included, since entries are matched against code — `each_listed_setting_is_refused_only_past_its_default`.
- Refuses `wrapcheck.ignore-sigs` and `wrapcheck.ignore-package-globs` at any list but their default, a part of it included, and accepts `[]` and the default, since entries are matched against code — `each_listed_setting_is_refused_only_past_its_default`.
- Refuses `nolintlint.allow-unused: true` and accepts false; accepts `nlreturn.block-size: 1` and refuses 2 — `each_listed_setting_is_refused_only_past_its_default`.
- Accepts `recvcheck.disable-builtin` true and false (rows `recvcheck built-in exclusions`, `recvcheck without built-in exclusions`), `testifylint.enable` (row `testifylint enable adds`), `goconst.match-constant` true and false (rows `goconst match-constant default`, `goconst match-constant off`), `protogetter.replace-first-arg-in-append` false and true (rows `protogetter append default`, `protogetter append first argument`), `protogetter.skip-any-generated` false and true (rows `protogetter generated default`, `protogetter skip generated`) and `exhaustruct_v5.enforce-patterns: []` (row `exhaustruct_v5 enforce-patterns default`), which leave nothing out — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Matches one key per `*`: `thelper.*.begin` is refused as `thelper.test.begin` and `unqueryvet.sql-builders.*` as `unqueryvet.sql-builders.gorm` — `each_listed_setting_is_refused_only_past_its_default`.
- Accepts a dependency policy: `depguard.rules` (row `dependency rules`), `gomodguard.allowed.modules` (row `allowed modules`) and `gomoddirectives.replace-allow-list` (row `allowed replacements`) — `config_silencer_why_names_the_first_key_that_leaves_out_findings`; the boolean allowances beside them are not lists, so `gomoddirectives.replace-allow-all`, `replace-local` and `retract-allow-no-explanation` are refused when true — `each_listed_setting_is_refused_only_past_its_default`; `gomodguard.blocked.local-replace-directives` and `gomodguard_v2.local-replace-directives` at false are the default and are accepted (rows `local replacements unblocked`, `local replacements unblocked, v2`) — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Accepts a value equal to the default (`errcheck.disable-default-exclusions: false`, `errorlint.errorf-multi: true`, `nilnil.only-two: true`, `lll.line-length: 120`) and a measure (`funlen.ignore-comments`) — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Refuses a value it cannot tell: `goconst.ignore-tests: "yes"`, and `revive.rules` holding a mapping, reported as `revive.rules` — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Refuses a revive setting under which revive runs no rules, once no key is refused on its own: `revive.severity` in YAML, `revive.max-open-files` in JSON and `revive.confidence` below its default in TOML; `revive.severity` beside `enable-default-rules: true` is accepted; the why names the key and says it is written without `enable-default-rules: true` or `enable-all-rules: true`, so revive runs none of its rules — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Refuses a bidichk block that sets some but not all nine of its characters true, once no key is refused on its own: `bidichk.right-to-left-override: true` alone in YAML; all nine true in JSON and `right-to-left-override: false` alone are accepted; the why names the key and says it is written without all nine of bidichk's characters set true, so bidichk checks only the characters set true — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Refuses `staticcheck.checks` written as an empty string, in YAML — `each_listed_setting_is_refused_only_past_its_default` — and in JSON — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Reads linter settings in JSON (`errorlint.asserts`) and TOML (`goconst.ignore-tests`) as well as YAML — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Matches settings without regard to ASCII case and reports `Linters.Settings.StaticCheck.Checks` as written — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Names `linters.exclusions` rather than its nested `paths` in YAML — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Refuses `formatters.exclusions` even for an empty mapping — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Refuses `issues.exclude` and `issues.exclude-rules` — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Refuses `issues.exclude-use-default` even when false — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Refuses `exclude-rules` at the root and inside an array item without adding an index to the path — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Refuses `run.skip-dirs` and `run.skip-files` — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Finds `linters.exclusions` in a TOML table and a JSON object — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Matches ASCII case variants and reports the spelling in the file — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Allows enabled linters, `issues.max-same-issues` and `run.timeout` — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Empty text gives no refusal — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- Invalid YAML, JSON or TOML names the file and format without quoting parser output — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.

## silences

- Null keeps the linter's default, so it is refused at no kind of setting — `silences_refuses_only_a_value_past_the_default`; `errorlint.errorf: null` and `cyclop.max-complexity: ~` are accepted — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- A boolean setting is refused at its silencing value and at anything that is not a boolean; an empty text counts as false — `silences_refuses_only_a_value_past_the_default`; `errorlint.errorf: ""` is refused — `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- An exclude list is refused when it holds an item its default does not; the default, a part of it and an empty list are not refused — `silences_refuses_only_a_value_past_the_default`.
- A selection is refused when a default item is absent; one that only adds and an empty one are not refused — `silences_refuses_only_a_value_past_the_default`.
- A list accepted only as its default is refused when it names an item outside the default or holds part of it; the default in any order, an empty list and null are not refused — `silences_refuses_only_a_value_past_the_default`.
- A checks list is refused when its default holds `all` and it does not, or when it takes out a check the default keeps; an empty list or an empty text, which runs no checks, is refused whatever the default holds, and null, which keeps the default, is not refused — `silences_refuses_only_a_value_past_the_default`; `staticcheck.checks` at `[]` and at an empty string is refused in YAML and JSON and `checks: null` is accepted — `each_listed_setting_is_refused_only_past_its_default`, `config_silencer_why_names_the_first_key_that_leaves_out_findings`.
- An enum is refused at its silencing values in any ASCII case, a boolean or a number counting as its text — `silences_refuses_only_a_value_past_the_default`.
- An `Above` level is refused above its default and a `Below` level below it; the default and the other side, a negative number at an `Above` level included, are not refused. A `Limit` is refused above its default or below zero, where a negative switches the limit off; the default and zero are not refused. Anything that is not a number, NaN included, is refused at all three — `silences_refuses_only_a_value_past_the_default`.
- A one-text setting (gosec's `#nosec` tag, testpackage's `skip-regexp`) is accepted at its default text only: it is refused at any other value, empty text included, and not at null — `silences_refuses_only_a_value_past_the_default`.
- A single scalar counts as a one-item list, and an empty text as an empty list — `silences_refuses_only_a_value_past_the_default`.
- A mapping is refused everywhere, a nested item is refused in every list kind, and a list is refused at an enum — `silences_refuses_only_a_value_past_the_default`.

## json_setting

- A boolean, a number and a text, an empty one included, keep their kind; null is Null, an empty mapping is an empty list as the YAML reader gives it, and any other mapping is Other — `json_setting_cases`.
- A list keeps each scalar item as its text, null as an empty one, and a nested item as None — `json_setting_cases`.

## yaml_setting_values

- Gives one value per entry that is not a sequence item, in order — `yaml_setting_values_cases`.
- A plain scalar is read by the YAML core schema as a boolean, a number or text; a quoted one is text, an empty one included; null is Null — `yaml_setting_values_cases`.
- A sequence is the list of its own items' texts, with None for a nested item, and stops before the next key — `yaml_setting_values_cases`.
- The same key in two items of a sequence gives each its own list — `yaml_setting_values_cases`.
- A mapping with keys is Other; an empty mapping or sequence is an empty list, since the entries do not tell them apart — `yaml_setting_values_cases`.

## revive_without_rules

- Names the first key directly under `linters.settings.revive` whose value is not zero, since revive then drops its default rules; a negative number, a list with items and a mapping are not zero — `revive_without_rules_names_the_first_setting_that_drops_the_default_rules`.
- False, zero, an empty text, null and an empty list are zero values, under which revive keeps its default rules — `revive_without_rules_names_the_first_setting_that_drops_the_default_rules`.
- `enable-default-rules: true` or `enable-all-rules: true` beside the other keys gives none; `enable-default-rules: false` does not — `revive_without_rules_names_the_first_setting_that_drops_the_default_rules`.
- Gives none when `revive` is not a comma part of the check, and passes over other linters' settings — `revive_without_rules_names_the_first_setting_that_drops_the_default_rules`.
- A key nested deeper than the direct settings does not count — `revive_without_rules_names_the_first_setting_that_drops_the_default_rules`.
- Matches keys without regard to ASCII case and gives the path as written — `revive_without_rules_names_the_first_setting_that_drops_the_default_rules`.

## bidichk_subset

- Names the first of the nine character keys under `linters.settings.bidichk` set true when fewer than all nine are true, since bidichk then checks only the true ones; eight true and one false is refused — `bidichk_subset_names_a_true_key_that_leaves_the_others_out`.
- All nine true, or none true, gives none: bidichk then checks all nine characters; false and null do not count as true — `bidichk_subset_names_a_true_key_that_leaves_the_others_out`.
- A value that is not a boolean, null or an empty text cannot be told, so its key is named: `right-to-left-override: "yes"` — `bidichk_subset_names_a_true_key_that_leaves_the_others_out`.
- Gives none when `bidichk` is not a comma part of the check, and passes over other linters' settings — `bidichk_subset_names_a_true_key_that_leaves_the_others_out`.
- Matches keys without regard to ASCII case and gives the path as written — `bidichk_subset_names_a_true_key_that_leaves_the_others_out`.

## golangci_lint_refusal

- Accepts comma-separated names made of lowercase ASCII letters, digits and underscores — `golangci_lint_refusal_refuses_what_is_not_a_linter_list`.
- Refuses `typecheck` even inside a list — `golangci_lint_refusal_refuses_what_is_not_a_linter_list`.
- Refuses empty names and trailing commas — `golangci_lint_refusal_refuses_what_is_not_a_linter_list`.
- Names the offending part for uppercase checks, spaces or punctuation — `golangci_lint_refusal_refuses_what_is_not_a_linter_list`.

## parse_golangci_lint

- Exit zero with clean or null Issues gives no hits — `parse_golangci_lint_reads_the_checked_linters_issues`.
- Missing Issues also gives no hits — `parse_golangci_lint_reads_the_checked_linters_issues`.
- Exit one keeps the selected linters' issues in output order with relative paths, coordinates and trailing whitespace removed — `parse_golangci_lint_reads_the_checked_linters_issues`.
- Zero line and column numbers independently become absent — `parse_golangci_lint_reads_the_checked_linters_issues`.
- Issues outside the folder give no hits — `parse_golangci_lint_reads_the_checked_linters_issues`.
- Other exit codes fail even with an empty issue list — `parse_golangci_lint_reads_the_checked_linters_issues`.
- A missing exit code fails with exit `none`.
- Invalid JSON or trailing output fails with an excerpt — `parse_golangci_lint_reads_the_checked_linters_issues`.
- A typecheck issue fails the run with its text even when not requested — `parse_golangci_lint_reads_the_checked_linters_issues`.

## run_golangci_lint

- A config golangci-lint reads that sets a key leaving out findings or files fails the rule before it runs, naming the file and the key; `staticcheck.checks` at `[]` or an empty string, under which the engine runs no checks, is one such key (rows `empty checks`, `empty string checks`), and `revive.severity` without `enable-default-rules`, under which revive runs no rules, is another (row `revive severity`), as is `bidichk.right-to-left-override: true` without the other eight characters, under which bidichk checks only that one (row `bidichk subset`) — `golangci_lint_reports_findings_and_unavailable_or_failed_runs`.
- Settings that leave nothing out run and report: `recvcheck.disable-builtin: false` reports recvcheck's finding (row `recvcheck built-in exclusions`), `nlreturn.block-size: 1` reports nlreturn's (row `nlreturn block size one`), and testpackage's default `skip-regexp` reports testpackage's (row `testpackage default skip`) — `golangci_lint_reports_findings_and_unavailable_or_failed_runs`.
- Selected packages run in batches in order without `./...` — `the_check_run_covers_the_module_or_runs_nothing_with_no_go_package_under_the_paths`.
- Hits come back in batch order — `the_check_run_covers_the_module_or_runs_nothing_with_no_go_package_under_the_paths`.
- Without selected paths scans the whole module with `./...` — `the_check_run_covers_the_module_or_runs_nothing_with_no_go_package_under_the_paths`.
- Selected paths without a Go package give NoFiles without a run — `the_check_run_covers_the_module_or_runs_nothing_with_no_go_package_under_the_paths`.
- A selected Go file narrows the run to its package — `golangci_narrows_by_package`.
- Uses the local toolchain, disables proxy and checksum lookups, sets PWD to the working directory and removes GOFLAGS — `run_golangci_lint_keeps_go_local_and_reads_the_engines_answer`.
- Returns selected findings in output order — `run_golangci_lint_keeps_go_local_and_reads_the_engines_answer`.
- An unknown linter gives UnknownCheck — `run_golangci_lint_keeps_go_local_and_reads_the_engines_answer`.
- A missing module fails with the exit code and stderr — `run_golangci_lint_keeps_go_local_and_reads_the_engines_answer`.
- A process launch error passes through — `run_golangci_lint_keeps_go_local_and_reads_the_engines_answer`.
- An unreadable explicit config two or more folders deep names the relative file in the failure with one separator per OS — `run_golangci_lint_explicit_config_nested_unreadable`.

## unknown_linters

- Returns the diagnostic when a quoted unknown linter exactly matches any comma part of the check — `unknown_linters_finds_the_line_naming_a_part_of_the_check`.
- A match later in the quoted list also counts — `unknown_linters_finds_the_line_naming_a_part_of_the_check`.
- Empty stderr, unrelated names and prefix matches give no diagnostic — `unknown_linters_finds_the_line_naming_a_part_of_the_check`.
- Ignores an unterminated quoted list — `unknown_linters_finds_the_line_naming_a_part_of_the_check`.
- Returns the first matching line trimmed when several match — `unknown_linters_finds_the_line_naming_a_part_of_the_check`, `run_golangci_lint_keeps_go_local_and_reads_the_engines_answer`.

## hadolint_answered

- No checks count zero characters even for DL1000 — `hadolint_answered_records`.
- With checks, matching results and DL1000 count, but unrelated results do not — `hadolint_answered_records`.
- An unreadable result stops the count at the preceding results — `hadolint_answered_records`.

## hadolint_cmd

- The command runs hadolint in the given folder with color and ignore pragmas disabled, SARIF output, the selected error code and the pinned config — `hadolint_cmd_args_and_env`.
- The base command ends in `--` before each ordered batch of files, each name one argument even with spaces or a leading dash — `hadolint_cmd_args_and_env`.
- The command removes the supplied environment names in order — `hadolint_cmd_args_and_env`.

## hadolint_config

- A named config resolves against the folder and wins even if absent — `hadolint_config_cases`.
- Without a name, local `.hadolint.yaml` wins over `.hadolint.yml` — `hadolint_config_cases`.
- Only `.hadolint.yml` present selects it — `hadolint_config_cases`.
- Neither local file gives no config even if a parent has one — `hadolint_config_cases`.

## hadolint_reads

- A readable named config is the only input — `hadolint_reads_lists_applicable_configs`.
- A missing named config gives no inputs even with a local default — `hadolint_reads_lists_applicable_configs`.
- Without a name only the local readable default counts, preferring `.yaml` to `.yml` — `hadolint_reads_lists_applicable_configs`.
- A parent config alone gives no inputs — `hadolint_reads_lists_applicable_configs`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `hadolint_reads_lists_applicable_configs`.
- An unreadable explicit config two or more folders deep names the file in its why with one separator per OS — `hadolint_reads_explicit_config_nested_unreadable`.

## hadolint_refusal

- Uppercase DL or SC followed by one or more ASCII digits passes the form check, including DL1000 — `hadolint_refusal_cases`.
- Empty checks, wrong or lowercase prefixes and ALL are refused by name — `hadolint_refusal_cases`.
- Missing digits, letters, spaces and lists after the prefix are refused — `hadolint_refusal_cases`.

## hadolint_vars

- Names starting with `HADOLINT_` survive in input order, including unknown variables — `hadolint_vars_picks_the_prefix`.
- A missing underscore or a later occurrence of the prefix does not match — `hadolint_vars_picks_the_prefix`.
- A different case matches on Windows only — `hadolint_vars_picks_the_prefix`.
- The bare prefix `HADOLINT_` also matches — `hadolint_vars_picks_the_prefix`.

## ignored_listed

- An item under top-level `ignored` stops the rule at its file and line, including quoted, tagged and aliased lists — `ignored_listed_cases`.
- Quoting or changing the ASCII case of the key does not bypass the refusal — `ignored_listed_cases`.
- A non-null scalar under `ignored` also stops the rule — `ignored_listed_cases`.
- Null and empty lists hide nothing — `ignored_listed_cases`.
- Other top-level keys, even with nested `ignored`, do not stop the rule — `ignored_listed_cases`.
- Unreadable YAML, duplicate keys and merges stop the rule with the file, line, cause and direction to put exceptions in the rule file — `ignored_listed_cases`.

## is_dockerfile

- Exact file names `Dockerfile` and `Containerfile` match in any folder — `is_dockerfile_cases`.
- A nonempty name before `.Dockerfile` matches but `.Dockerfile` alone does not — `is_dockerfile_cases`.
- Different case, extra suffixes and matches only in a directory name do not count — `is_dockerfile_cases`.
- A missing or non-UTF-8 file name does not match — `is_dockerfile_cases`.

## not_listed

- A listed code passes even if off by default — `not_listed_cases`.
- An unlisted code including DL1000 returns NotListed naming the code and list version — `not_listed_cases`.
- An unlisted SC code also explains why hadolint has no listed ShellCheck codes — `not_listed_cases`.
- An unreadable list fails without an exit code and names the list and cause — `not_listed_cases`.

## parse_hadolint

- A SARIF log returns only the requested code's hits with relative paths, positions and messages even on exit 1 — `parse_hadolint_cases`.
- A clean log or absent code returns no hits — `parse_hadolint_cases`.
- A config parse error on stderr takes precedence over valid or empty stdout — `parse_hadolint_cases`.
- DL1000 fails the run with the Dockerfile path, line and diagnostic even for another check — `parse_hadolint_cases`.
- With several DL1000 hits only the first is reported, without a line suffix if its line is absent — `parse_hadolint_cases`.
- Empty stdout or a second output format fails as invalid SARIF — `parse_hadolint_cases`.
- A selected or DL1000 result outside the rule folder fails with its URI — `parse_hadolint_cases`.

## answered_chars

- Empty input counts zero — `answered_chars_records`.
- Answering records contribute Unicode characters including newlines, not bytes — `answered_chars_records`.
- Non-answers contribute nothing and counting continues — `answered_chars_records`.
- The first unreadable record ends counting, giving zero if first — `answered_chars_records`.

## availability_of

- Without a rule a usable local engine is available in its folder — `availability_in_finds_local_eslint`.
- An engine without an adapter is unavailable for its rule — `rule_availability_in_cases`.
- A missing dependency makes the rule unavailable without probing the engine — `rule_availability_checks_version_and_skips_missing_dependencies`.
- A supported check is available but a check requiring a newer version is unavailable with a reason — `rule_availability_checks_version_and_skips_missing_dependencies`.
- A usable Git `line_refs` rule additionally requires ripgrep to be available — `rule_availability_in_cases`.

## beside_top

- The top name and exact `base` are excluded — `names_beside_top_exclude_top_and_base_and_are_sorted`.
- Other names including similar ones come back sorted — `names_beside_top_exclude_top_and_base_and_are_sorted`.
- Empty input or only excluded names gives an empty list — `names_beside_top_exclude_top_and_base_and_are_sorted`.

## listing_failed

- Missing Git for a non-Git rule becomes a version control failure without an exit code — `listing_failed_fails_a_non_git_rule_on_git_absent`.
- A Git rule keeps the missing-program stop — `listing_failed_fails_a_non_git_rule_on_git_absent`.
- Other listing failures pass through unchanged for either engine kind — `listing_failed_fails_a_non_git_rule_on_git_absent`.

## repo_top_or_none

- Successful repository lookup returns the top folder — `listed_in_folder_states`.
- Failed lookup with a visible `.git` entry preserves the failure — `listed_in_folder_states`.
- Failed lookup without a visible `.git` here or above returns no top, even for cancellation — `listed_in_folder_states`.

## stop_unless_outside_repository

- A `.git` entry in the folder preserves the stop even for missing Git — `stop_unless_outside_repository_requires_git_and_no_dotgit_above_or_here`.
- A `.git` entry in an ancestor also preserves the stop — `stop_unless_outside_repository_requires_git_and_no_dotgit_above_or_here`.
- Without either entry the stop clears, even for missing Git or a `.git` elsewhere — `stop_unless_outside_repository_requires_git_and_no_dotgit_above_or_here`.

## untracked_range_end

- An untracked file's range starts at line 1; the function returns the exclusive end, one more than the line count, so one line gives `1..2` — `untracked_range_end_cases`.
- An empty file returns end 1 for the empty range `1..1` — `untracked_range_end_cases`.
- `u32::MAX - 1` lines return the largest end, `u32::MAX` — `untracked_range_end_cases`.
- `u32::MAX` or more lines return no end, including when adding one would overflow `usize` — `untracked_range_end_cases`.

## layer_hits

- A dependency on a later layer gives a hit at the relative manifest without line or column, naming both folders and layers — `a_dependency_in_a_later_layer_is_a_hit`.
- Same and earlier layers give no hit — `a_dependency_in_a_later_layer_is_a_hit`.
- A dependency outside the rule folder or under no layer gives no hit — `a_dependency_in_a_later_layer_is_a_hit`.
- A package under no layer gives no hit — `a_dependency_in_a_later_layer_is_a_hit`.
- A manifest outside the rule folder or without a parent gives no hit — `a_dependency_in_a_later_layer_is_a_hit`.
- Placement overrides apply at either end of a dependency — `a_dependency_in_a_later_layer_is_a_hit`.
- Repeated hits appear once in package order — `a_dependency_in_a_later_layer_is_a_hit`.
- Distinct hits within one package keep dependency order — `a_dependency_in_a_later_layer_is_a_hit`.

## layer_of

- A layer folder and its descendants take its zero-based index — `the_deepest_folder_holding_rel_gives_its_layer`.
- The deepest matching folder wins, including an explicit placement and its descendants — `the_deepest_folder_holding_rel_gives_its_layer`.
- A partial folder name does not match — `the_deepest_folder_holding_rel_gives_its_layer`.
- The root and folders outside all layers have no index — `the_deepest_folder_holding_rel_gives_its_layer`.

## layers_refusal

- Both engines accept `layers` — `only_layers_is_let_through`.
- Any other check is refused naming the engine and its sole check — `only_layers_is_let_through`.

## manifests_in_scope

- Matching Cargo and Swift manifests supply the checked paths — `cargo_lower_depends_on_higher`, `swift_lower_depends_on_higher`.
- No matching manifests gives an empty list — `manifests_in_scope_cases`.
- Manifests outside the rule's path scope are excluded — `manifests_in_scope_cases`.
- Multiple retained manifests are sorted by path — `manifests_in_scope_cases`.
- A source listing failure stops manifest selection — `manifests_in_scope_cases`.

## read_layers

- A nonempty ordered list accepts nested folders and normalizes dot components and trailing slashes — `good_params_are_read`.
- Missing or empty `place` gives no overrides — `good_params_are_read`.
- Placement keys and targets normalize to folders and targets become zero-based layer indices — `good_params_are_read`.
- An unknown parameter is refused before missing layers — `each_refusal_names_the_param_and_the_item`.
- Missing `layers` is refused even with `place` — `each_refusal_names_the_param_and_the_item`.
- An empty list, non-list or non-string item is refused as `layers` — `each_refusal_names_the_param_and_the_item`.
- Absolute paths and glob characters are refused by item — `each_refusal_names_the_param_and_the_item`.
- Empty folders, dot-only paths, empty components and parent steps are refused — `each_refusal_names_the_param_and_the_item`.
- Duplicate normalized layers fail before an invalid placement table — `each_refusal_names_the_param_and_the_item`.
- A non-table `place` or non-string target is refused — `each_refusal_names_the_param_and_the_item`.
- A placement key must itself be a plain folder — `each_refusal_names_the_param_and_the_item`.
- Repeated placement keys or collisions with layers after normalization are refused — `each_refusal_names_the_param_and_the_item`.
- An unknown target, even a subfolder of a layer, is refused by name — `each_refusal_names_the_param_and_the_item`.

## applying_configs

- Each file inherits the nearest config up to the rule folder — `applying_configs_cases`.
- Within one folder JSONC beats JSON, JSON beats YAML and YML beats CJS — `applying_configs_cases`.
- Shared configs appear once, in first file order — `applying_configs_cases`.
- No applicable config adds nothing, including configs below the file or in sibling folders — `applying_configs_cases`.

## cctao_options

- The options module has a bare `.markdownlint-cli2.cjs` file name — `cctao_options_names_and_sets_the_module`.
- The module disables inline configuration, fixing, banners and progress and prints results as JSON — `cctao_options_names_and_sets_the_module`.

## check_off_why

- No settings or only unrelated keys leave the rule on — `check_off_why_cases`.
- The first case-insensitive `default` sets the baseline — `check_off_why_cases`.
- The last matching ID, alias or tag overrides any default regardless of ASCII case — `check_off_why_cases`.
- An off rule names the config, canonical ID and decisive key as written; an on rule gives no reason — `check_off_why_cases`.

## markdownlint_cli2::config_stop

- An options file fails the run before check lookup — `config_stop_cases`.
- An unknown name or group tag returns NotListed before checking rule settings — `config_stop_cases`.
- No applicable config or an enabled check lets the run proceed — `config_stop_cases`.
- Formats other than JSON, YAML and YML fail with the config path — `config_stop_cases`.
- File read errors fail with the path and cause — `config_stop_cases`.
- Invalid JSON or ambiguous YAML fails with the path and parse reason — `config_stop_cases`.
- A top-level `extends` fails rather than following another config — `config_stop_cases`.
- Any applicable config disabling the check makes it unavailable with the config and deciding key — `config_stop_cases`.
- An unsupported config two folders deep is named with one separator per OS — `config_stop_nested_path`.

## is_markdown_source

- Lowercase `md` and `markdown` extensions match — `is_markdown_source_cases`.
- Other extensions including uppercase MD and mdx do not match — `is_markdown_source_cases`.
- A missing extension or bare `.md` does not match — `is_markdown_source_cases`.

## json_settings

- An empty object gives no settings — `json_settings_cases`.
- Top-level settings keep file order and distinct case spellings — `json_settings_cases`.
- False, null and empty strings are off — `json_settings_cases`.
- Numeric zero including negative and floating zero is off; nonzero numbers are on — `json_settings_cases`.
- True, nonempty strings and arrays including empty arrays are on — `json_settings_cases`.
- Rule objects are on unless their direct lowercase `enabled` value is falsy — `json_settings_cases`.
- A default object is on regardless of `enabled` — `json_settings_cases`.
- Exact duplicate top-level keys and repeated rule `enabled` keys fail by name — `json_settings_cases`.
- Repetition inside unrelated nested options is ignored — `json_settings_cases`.
- A non-object, comments, trailing commas or text after the object fail parsing — `json_settings_cases`.

## markdownlint_answered

- Invalid JSON or no matching rule counts zero — `markdownlint_answered_counts_records`.
- Matching IDs and aliases ignore ASCII case and count each raw result's characters once, not its bytes or array separators — `markdownlint_answered_counts_records`.
- An unreadable rule-name list stops counting at the previous result — `markdownlint_answered_counts_records`.

## markdownlint_reads

- Otherwise applicable readable configs appear once as full paths in file order — `markdownlint_reads_lists_applicable_configs`.
- Configs above the rule folder or in unrelated folders are omitted — `markdownlint_reads_lists_applicable_configs`.
- A config the engine would read that is there but unreadable fails the reads list — `markdownlint_reads_lists_applicable_configs`.
- An unreadable config two folders deep is named with one separator per OS — `markdownlint_reads_nested_unreadable`.

## markdownlint_refusal

- Nonempty ASCII letters, digits and hyphens pass even for unlisted names — `markdownlint_refusal_cases`.
- An empty name is refused — `markdownlint_refusal_cases`.
- Spaces, underscores, lists and non-ASCII characters are refused by name — `markdownlint_refusal_cases`.

## markdownlint_version

- The first nonblank stdout line may have leading spaces; the CLI banner gives its digit-led version word even on exit 2 — `markdownlint_version_reads_the_banner_whatever_the_exit`.
- Empty output, another program or a later banner gives no version — `markdownlint_version_reads_the_banner_whatever_the_exit`.
- A word not starting with an ASCII digit gives no version — `markdownlint_version_reads_the_banner_whatever_the_exit`.
- A banner ending at `v` without a version word gives no version — `markdownlint_version_reads_the_banner_whatever_the_exit`.

## md_rule_of

- An ID or alias selects its rule ignoring ASCII case — `md_rule_of_cases`.
- Tags, partial IDs and unknown names select no rule — `md_rule_of_cases`.

## options_file_why

- An options file in the rule folder takes precedence over one below it — `options_file_why_cases`.
- An options file on the way to a checked file stops the run naming its relative path — `options_file_why_cases`.
- When several names match in one folder the first preferred name wins — `options_file_why_cases`.
- Missing options or options only above the root, below a file or in a sibling give no reason — `options_file_why_cases`.
- An options file two folders deep is named with one separator per OS — `options_file_why_nested_path`.

## parse_markdownlint

- IDs and aliases match without regard to ASCII case and give relative paths, lines and the first range column — `parse_markdownlint_cases`.
- A null range gives no column — `parse_markdownlint_cases`.
- An empty range also gives no column — `parse_markdownlint_cases`.
- The message joins names with slashes and appends only nonempty detail and context to the description — `parse_markdownlint_cases`.
- A narrower folder rebases included paths and omits outside files — `parse_markdownlint_cases`.
- A clean array or unreported check gives no hits — `parse_markdownlint_cases`.
- Empty, banner-only or non-array output fails with the start of the output — `parse_markdownlint_cases`.
- A malformed result invalidates the entire array even if for another rule — `parse_markdownlint_cases`.

## run_markdownlint_with

- Paths run in batches with a colon before each name and hits come back in batch order — `run_markdownlint_with_batches_in_order`.
- Listing failure stops before running — `run_markdownlint_with_cases`.
- No file in rule scope and no file under the requested paths give distinct no-file reasons — `run_markdownlint_with_cases`.
- Only files in both scopes contribute configs; without a path restriction all in-scope files count — `run_markdownlint_with_cases`.
- Options conflicts, unlisted checks and disabled checks stop without running or recording output — `run_markdownlint_with_cases`.
- Failure to write temporary options fails without an exit code and names the cause — `run_markdownlint_with_cases`.
- Literal file arguments are prefixed with `:` — `run_rules_listed_markdownlint_shares_scoped_and_unscoped_rules`.
- Files are sorted before the command runs with the temporary options module — `run_markdownlint_with_cases`.
- The temporary module is discarded even if execution fails and the execution error passes through — `run_markdownlint_with_cases`.
- Unparseable output becomes a run failure with the engine diagnostics — `run_markdownlint_with_cases`.
- A successful run returns matching findings or an empty list and ignores inline disables — `markdownlint_rule_reports_findings_configs_and_availability`.

## yaml_settings

- Empty, comment-only or marker-only text gives no settings — `yaml_settings_cases`.
- Flow text accepts a plain JSON object but rejects JSONC and non-JSON flow YAML — `yaml_settings_cases`.
- A non-mapping top level fails — `yaml_settings_cases`.
- Repeated keys and top-level keys containing `=` fail — `yaml_settings_cases`.
- Mapping settings retain file order and replay aliases — `yaml_settings_cases`.
- Plain null, false, zero and NaN are off; other plain scalars are on — `yaml_settings_cases`.
- A number underflowing to zero is off but a nonzero exponent value is on — `yaml_settings_cases`.
- Empty quoted strings are off and unambiguous nonempty strings are on — `yaml_settings_cases`.
- Ambiguous quoted or tagged falsy spellings fail at their line even under `enabled` — `yaml_settings_cases`.
- Only a direct falsy `enabled` turns a rule mapping off; nested options and deeper keys do not — `yaml_settings_cases`.
- Sequences and default mappings stay on even with a disabled child — `yaml_settings_cases`.

## mypy::config_suppression

- The first silencing setting in file order names the file, section and key — `config_suppression_names_the_first_silencing_setting`.
- True `ignore_errors` silences every check globally or per module; false does not — `config_suppression_names_the_first_silencing_setting`.
- Only a per-module disable list containing the exact check silences it, including TOML overrides — `config_suppression_names_the_first_silencing_setting`.
- Global disable lists and lists of other codes do not silence the check — `config_suppression_names_the_first_silencing_setting`.
- True `ignore_missing_imports` silences only `import-not-found` and `import-untyped` — `config_suppression_names_the_first_silencing_setting`.
- Invalid `.toml` fails with the file name and TOML error — `config_suppression_names_the_first_silencing_setting`.

## config_true

- `1`, `yes`, `true` and `on` are true regardless of case — `config_true_reads_configparser_truth_words`.
- False words, abbreviations, unknown words and empty text are false — `config_true_reads_configparser_truth_words`.
- Surrounding whitespace prevents a match — `config_true_reads_configparser_truth_words`.

## ini_settings

- `[mypy]` supplies global settings and `[mypy-…]` and `[DEFAULT]` supply per-module settings in file order — `ini_settings_reads_mypy_sections_as_configparser_does`.
- Keys are lowercased and split at the first `=` or colon; dashes do not substitute for underscores — `ini_settings_reads_mypy_sections_as_configparser_does`.
- Both ignore flags use truth words and retain inline comment text — `ini_settings_reads_mypy_sections_as_configparser_does`.
- Disabled codes split at commas and newlines with whitespace and empty entries dropped — `ini_settings_reads_mypy_sections_as_configparser_does`.
- Deeper indentation continues a value across blank lines and full-line comments — `ini_settings_reads_mypy_sections_as_configparser_does`.
- Empty input, unsectioned keys, unrelated sections and unknown keys contribute nothing — `ini_settings_reads_mypy_sections_as_configparser_does`.
- A non-continuation line with neither a valid header nor a separator adds no setting — `ini_settings_reads_mypy_sections_as_configparser_does`.

## is_python_source

- Lowercase final `py` and `pyi` extensions match — `is_python_source_cases`.
- Missing, uppercase, compiled and other final extensions do not match — `is_python_source_cases`.

## Message::answers

- An error with a selected code answers — `answers_requires_a_checked_error`.
- A note does not answer even with the requested code — `answers_requires_a_checked_error`.
- An absent or unselected code does not answer — `answers_requires_a_checked_error`.

## messages

- Messages keep input order and original lines including any terminating newline — `messages_preserves_lines_and_checks_blocking_errors`.
- Blank and whitespace-only lines contribute no records — `messages_preserves_lines_and_checks_blocking_errors`.
- A malformed nonblank line fails the batch rather than returning partial results — `messages_preserves_lines_and_checks_blocking_errors`, `mypy_answered_records`.
- Exit 2 permits a syntax check when at least one error is present and all errors are syntax errors — `messages_preserves_lines_and_checks_blocking_errors`, `parse_mypy_cases`.
- Exit 2 blocks other checks or non-syntax errors, naming the blocked check and first error — `parse_mypy_cases`, `mypy_answered_records`.
- Exit 2 without a readable error reports the start of the output — `parse_mypy_cases`.
- With no requested checks even exit 2 leaves only JSON validation — `messages_preserves_lines_and_checks_blocking_errors`.

## mypy_answered

- Matching errors count Unicode characters including present newlines across checks on exits 0 and 1 — `mypy_answered_records`.
- Notes and unmatched errors contribute zero — `mypy_answered_records`.
- An unreadable record discards the whole count including earlier answers — `mypy_answered_records`.
- Exit 2 counts syntax-only answers for syntax alone — `mypy_answered_records`.
- A blocking error or another requested check on exit 2 gives zero — `mypy_answered_records`.

## mypy_cmd

- The command runs mypy in the given folder with JSON output, no cache and the requested error code enabled — `mypy_cmd_cases`.
- A pinned path follows `--config-file=` in one argument — `mypy_cmd_cases`.
- No config gives an explicit empty `--config-file=` — `mypy_cmd_cases`.
- Files follow `--` in order including dash-led names and stubs — `mypy_cmd_cases`.

## mypy_config

- The nearest qualifying folder wins through the repository top inclusive, never above — `mypy_config_finds_the_file_mypy_reads`.
- Outside the top only the given folder is searched — `mypy_config_finds_the_file_mypy_reads`.
- In one folder `mypy.ini` precedes `.mypy.ini`, then `pyproject.toml`, then `setup.cfg`; even an empty INI counts — `mypy_config_finds_the_file_mypy_reads`.
- Invalid TOML or a project without a `tool.mypy` table is skipped — `mypy_config_finds_the_file_mypy_reads`.
- A trimmed `[mypy]` line qualifies `setup.cfg` but a module section alone does not — `mypy_config_finds_the_file_mypy_reads`.
- No qualifying file gives no path — `mypy_config_finds_the_file_mypy_reads`.

## mypy_reads

- A named config resolves against the rule folder and blocks discovery — `mypy_reads_lists_the_pinned_config`.
- A missing named config gives no inputs despite a local default — `mypy_reads_lists_the_pinned_config`.
- Otherwise only the discovered config within the repository counts — `mypy_reads_lists_the_pinned_config`.
- No config or a user config alone gives no inputs — `mypy_reads_lists_the_pinned_config`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `mypy_reads_lists_the_pinned_config`.
- An unreadable explicit config two or more folders deep names the file in its why with one separator per OS — `mypy_reads_explicit_config_nested_unreadable`.

## mypy_refusal

- A lowercase ASCII letter followed by lowercase letters or digits in single-hyphen-separated words passes — `mypy_refusal_cases`.
- Empty text, a leading digit or capitals are refused — `mypy_refusal_cases`.
- Leading, trailing or repeated hyphens are refused — `mypy_refusal_cases`.
- Lists, spaces and underscores are refused by name — `mypy_refusal_cases`.

## parse_mypy

- Selected errors yield relative paths, positive lines, one-based columns and message text without hints — `parse_mypy_cases`.
- Notes, other codes and files outside the rule folder give no hits — `parse_mypy_cases`.
- Clean output gives no hits — `clean_file_passes`.
- Nonpositive lines and lines above `u32::MAX` give no line — `parse_mypy_cases`.
- Negative columns and columns above `u32::MAX` give no column — `parse_mypy_cases`.
- Column `u32::MAX`, which has no one-based column in `u32`, gives no column — `parse_mypy_cases`.
- Exit 2 returns syntax hits in order for syntax-only errors but propagates blocking failures otherwise — `parse_mypy_cases`.
- Malformed JSON fails the entire parse — `parse_mypy_cases`.

## python_files

- Python source files reach the check — `violation_is_found`.
- Python stub files are also included — `python_files_selects_sources_or_reports_listing_failure`.
- No Python sources gives an empty selection — `python_files_selects_sources_or_reports_listing_failure`.
- A source listing failure passes through — `python_files_selects_sources_or_reports_listing_failure`.

## read_message

- A JSON error with a code and a note without one both decode — `read_message_decodes_json_lines`.
- Non-JSON text fails decoding — `read_message_decodes_json_lines`.
- Missing required fields or incompatible field types fail decoding — `read_message_decodes_json_lines`.

## toml_settings

- No `tool.mypy` table gives no settings — `toml_settings_reads_tool_mypy_and_its_overrides`.
- Global settings and per-module overrides retain file order with overrides numbered from one — `toml_settings_reads_tool_mypy_and_its_overrides`.
- Ignore flags accept booleans and string truth words — `toml_settings_reads_tool_mypy_and_its_overrides`.
- Disabled codes come from a string array or comma-separated text, trimmed with empty codes dropped — `toml_settings_reads_tool_mypy_and_its_overrides`.
- Unknown, dashed and differently cased keys are ignored — `toml_settings_reads_tool_mypy_and_its_overrides`.
- Wrong value types, non-table overrides and non-string array members are ignored — `toml_settings_reads_tool_mypy_and_its_overrides`.
- Malformed TOML returns its parse error — `toml_settings_reads_tool_mypy_and_its_overrides`.

## unknown_code

- An exact item in the invalid-code list returns the matching stderr line — `unknown_code_cases`.
- Other codes and prefix-only matches give no line — `unknown_code_cases`.
- Empty stderr or no invalid-code marker gives no line — `unknown_code_cases`.
- Whitespace around a code after a comma is trimmed for matching — `unknown_code_cases`.
- The returned line is trimmed — `unknown_code_cases`.
- Multiple matching lines return only the first — `unknown_code_cases`.

## answered

- Exit zero returns the tool output even when its contents are not valid manifest JSON — `answered_cases`.
- A nonzero exit fails with the exit code and stderr in preference to stdout — `answered_cases`.
- Empty stderr on failure falls back to stdout — `answered_cases`.
- A process ending without a status fails without an exit code — `answered_cases`.
- A failure to run the tool passes through unchanged — `answered_cases`.

## build_index_cmd

- The command builds the package and tests at the root with swiftbuild, the supplied scratch path and automatic resolution disabled — `build_index_cmd_cases`.

## describe_package_cmd

- The command requests a JSON package description at the package root with the supplied scratch path — `describe_package_cmd_cases`.

## dump_package_cmd

- The command requests `swift package dump-package` at the package root with the supplied scratch path — `dump_package_cmd_cases`.

## local_dependencies

- File-system paths are returned as printed in manifest order without remote dependencies — `remote_and_local`, `two_local_in_order`.
- Older Swift `local` entries also supply paths — `older_swift_local`.
- No local dependencies gives an empty list — `no_local_dependencies`.
- Non-JSON output fails parsing — `invalid_local_manifests_quote_output`.
- Missing dependencies or a malformed local path fails with the start of the output — `invalid_local_manifests_quote_output`.

## package_subject

- The root is `the package` even at the repository top — `periphery_tidy_root`, `periphery_tidy_root_is_top`.
- Another package below the top is named relative to it — `periphery_local_package_paths`.
- A non-root package at the top is `the local package .` — `periphery_tidy_top`.
- A non-root package outside the repository keeps its full path — `periphery_local_package_paths`.

## parse_periphery

- `all` returns every in-folder result in output order with kind, name, hint, line and column — `parse_periphery_cases`.
- A specific hint selects only matching results and an absent hint gives no hits — `parse_periphery_cases`.
- Multiple hints appear together separated by commas and spaces — `parse_periphery_cases`.
- Absolute and working-directory-relative locations become rule-relative paths; outside files are skipped — `parse_periphery_cases`.
- A selected location missing its position fails the parse — `parse_periphery_cases`.
- The final two colon-separated fields must fit unsigned 32-bit positions; zero is accepted — `parse_periphery_cases`.
- Earlier colons stay in the path — `parse_periphery_colon_path`.
- On Windows, a location whose first part is drive-like (`a:b.swift:1:1` at the package root) joins as a drive-relative path, so its hit is dropped as outside the folder. NTFS reads the colon as a stream separator, so no regular file `a:b.swift` exists to report — `parse_periphery_drops_a_drive_like_first_part_on_windows` (Windows only).
- An unselected result's location text need not be parseable — `parse_periphery_cases`.
- Invalid JSON and non-array output fail parsing — `parse_periphery_cases`.
- A malformed result object fails the whole array before hint filtering — `parse_periphery_cases`.

## periphery_answered

- Invalid JSON or no matching hints gives zero — `periphery_answered_counts_records`.
- `all` counts every readable result — `periphery_answered_counts_records`.
- Matching hints count each raw result's Unicode characters once even for multiple matches — `periphery_answered_counts_records`.
- An unreadable hints list stops the count at earlier results — `periphery_answered_counts_records`.

## periphery_cmd

- The command scans quietly in the package root as JSON without building or checking for updates — `periphery_cmd_cases`.
- The supplied index store, JSON package manifest and config are separate path arguments — `periphery_cmd_cases`.

## periphery_refusal

- `all` and each of the six exact Periphery hints are accepted — `periphery_refusal_cases`.
- Empty, unknown and differently cased checks are refused with the accepted choices — `periphery_refusal_cases`.

## remote_dependencies

- Source-control identities are returned without local package paths — `remote_dependencies_cases`.
- Registry identities also count, with package dependencies in manifest order before binary targets — `remote_dependencies_cases`.
- Binary targets with URLs contribute their names and URLs but local binaries do not — `remote_dependencies_cases`.
- No dependencies or remote binaries gives an empty list — `remote_dependencies_cases`.
- Non-JSON output fails parsing — `remote_dependencies_cases`.
- Missing or malformed dependency or target data fails with the start of the output — `remote_dependencies_cases`.

## run_periphery

- A failed look at Package.swift while choosing the root fails the rule with `unreadable_why`, never a parent root (ADR 0132) — `run_periphery_failed_look_at_package_root`.
- Failure to find the repository top stops the run — `run_periphery_stops_at_the_failed_step`.
- No package manifest at or above the rule folder within the repository makes Periphery unavailable — `no_package_is_not_available`, `bounds_package_above_repo_is_not_available`.
- Scratch folder creation failure reports its cause without an exit code — `run_periphery_stops_at_the_failed_step`.
- Direct or nested remote dependencies and remote binary targets make the package unavailable before building — `remote_dependency_is_not_available`, `local_deps_nested_remote_is_not_available`, `bounds_remote_binary_is_not_available`.
- A local dependency outside the repository stops the build as unavailable — `local_deps_outside_repo_is_not_available`.
- A cycle of local dependencies can finish cleanly — `local_deps_cycle_builds_cleanly`.
- A failed manifest inspection, package description or index build stops the run before scanning — `run_periphery_stops_at_the_failed_step`.
- Failure to write the description or empty config fails the run without an exit code — `run_periphery_stops_at_the_failed_step`.
- A build without a resolvable index store fails with the expected store path — `run_periphery_stops_at_the_failed_step`.
- A scan execution failure passes through — `run_periphery_stops_at_the_failed_step`.
- Malformed scan output becomes a run failure — `run_periphery_stops_at_the_failed_step`.
- An unused declaration yields a positioned finding without changing the package or leaving scratch files — `found_unused_function`.
- A clean package returns no hits — `clean_package`.

## is_php_source

- A final extension of `php` selects the file — `is_php_source_cases`.
- Other extensions, including `PHP`, and names without an extension do not — `is_php_source_cases`.

## no_php_analysed

- A trimmed stderr line ending in `No files found to analyse.` means no file was analysed — `no_php_analysed_cases`.
- Text after that sentence prevents a match — `no_php_analysed_cases`.
- Empty or unrelated stderr gives false — `no_php_analysed_cases`.

## parse_phpstan

- A report with findings gives one hit per message in file-key then message order, with relative path, line, no column and message text, even on exit 1 — `parse_phpstan_cases`.
- A trait key loses its trailing ` (in context of …)` before path matching — `parse_phpstan_cases`.
- A null line leaves the hit without a line — `parse_phpstan_cases`.
- Files outside the folder contribute nothing — `parse_phpstan_cases`.
- A clean report gives no hits — `parse_phpstan_cases`.
- A top-level error fails the report with the first error text — `parse_phpstan_cases`.
- Invalid report data fails with the start of stdout, or stderr when stdout is empty — `parse_phpstan_cases`.

## phpstan_config

- The wrapper quotes the supplied path, sets `tmpDir` to `cache` and clears `ignoreErrors` and both exclusion lists — `phpstan_config_cases`.
- A single quote or percent sign fails with the offending path — `phpstan_config_cases`.
- A newline or carriage return fails with the offending path — `phpstan_config_cases`.
- A non-UTF-8 path fails with its display form and the encoding problem — `phpstan_config_refuses_a_path_not_utf8`.

## phpstan_reads

- A readable rule config alone is listed — `phpstan_reads_lists_applicable_configs`.
- A missing rule config gives no paths even with a default present — `phpstan_reads_lists_applicable_configs`.
- Without a rule config only the first available default in the folder is listed — `phpstan_reads_lists_applicable_configs`.
- A config only in a parent folder gives no paths — `phpstan_reads_lists_applicable_configs`.
- A non-file config does not count; an unreadable one fails the reads list — `phpstan_reads_lists_applicable_configs`.
- An unreadable explicit config two or more folders deep names the file in its why with one separator per OS — `phpstan_reads_explicit_config_nested_unreadable`.

## phpstan_refusal

- Nonempty ASCII digits pass, including 0, 10 and levels above 10 — `phpstan_refusal_cases`.
- Exactly `max` passes; `MAX` does not — `phpstan_refusal_cases`.
- Empty, signed, padded, comma-separated or other non-level text is refused with the expected levels — `phpstan_refusal_cases`.

## repo_config

- The rule path relative to the folder wins even when absent — `repo_config_cases`.
- Otherwise the first existing name wins: `.phpstan.neon`, `phpstan.neon`, `.phpstan.neon.dist`, `phpstan.neon.dist`, `.phpstan.dist.neon`, `phpstan.dist.neon` — `repo_config_cases`.
- No recognized name gives no config — `repo_config_cases`.
- Both explicit and discovered paths use plain disk form for a verbatim drive folder — `repo_config_cases`.

## unknown_level

- The first trimmed stderr line starting `Level config file ` and ending `config.level<check>.neon was not found.` supplies the reason — `unknown_level_cases`.
- Another level, even one ending in the requested digits, does not match — `unknown_level_cases`.
- Empty or unrelated stderr gives no reason — `unknown_level_cases`.

## is_java_source

- A final `java` extension selects the file — `is_java_source_cases`.
- Uppercase, non-final, other or missing extensions do not — `is_java_source_cases`.

## java_files

- Tracked and untracked Java sources under the folder are eligible — `violation`, `whole_category`.
- Ignored Java files are omitted — `ignored_java_is_not_checked`.
- A folder containing only non-Java files gives an empty list — `no_java`.
- A repository listing failure stops selection rather than giving an empty list — `run_pmd_with_hands_pmd_the_files_the_rule_applies_to`.

## parse_pmd

- Exit 0 with a clean SARIF report gives no hits — `parse_pmd_reads_the_log_on_exit_0_or_4_and_fails_otherwise`.
- Exit 4 gives the SARIF findings even when their bare rule IDs differ from the check — `parse_pmd_reads_the_log_on_exit_0_or_4_and_fails_otherwise`.
- Invalid SARIF on exit 0 or 4 is a parse error — `parse_pmd_reads_the_log_on_exit_0_or_4_and_fails_otherwise`.
- Exit 5 fails for unchecked files even with a report — `parse_pmd_reads_the_log_on_exit_0_or_4_and_fails_otherwise`.
- Any other or missing exit code fails with the status and start of the output — `parse_pmd_reads_the_log_on_exit_0_or_4_and_fails_otherwise`.

## pmd_refusal

- A lowercase Java category XML reference passes even for an unknown category — `pmd_refusal_refuses_all_but_java_category_and_rule_references`.
- An optional rule name starts with an ASCII capital and allows letters and digits only — `pmd_refusal_refuses_all_but_java_category_and_rule_references`.
- A comma list of valid references passes — `pmd_refusal_refuses_all_but_java_category_and_rule_references`.
- Empty input or an empty list part is refused — `pmd_refusal_refuses_all_but_java_category_and_rule_references`.
- A category in another language is refused as non-Java — `pmd_refusal_refuses_all_but_java_category_and_rule_references`.
- Files, URLs, missing `.xml` and extra path components are refused — `pmd_refusal_refuses_all_but_java_category_and_rule_references`.
- An empty category or one containing anything but lowercase ASCII letters is refused — `pmd_refusal_refuses_all_but_java_category_and_rule_references`.
- With several invalid parts the refusal identifies the first — `pmd_refusal_refuses_all_but_java_category_and_rule_references`.

## pmd_version

- Exit 0 gives the second word of the first stdout line starting `PMD `, past any banner — `pmd_version_reads_the_pmd_line_past_the_banner`.
- No PMD line gives no version — `pmd_version_reads_the_pmd_line_past_the_banner`.
- A PMD line without a second word gives no version — `pmd_version_reads_the_pmd_line_past_the_banner`.
- An unsuccessful probe gives no version even with a version line — `pmd_version_reads_the_pmd_line_past_the_banner`.

## run_pmd

- Java files yield the selected rule, category or comma list's findings relative to the folder — `violation`, `whole_category`, `comma_separated_checks`.
- A clean source gives no findings and an ignored violation adds none — `clean`, `ignored_java_is_not_checked`.
- A `NOPMD` marker does not hide a violation — `nopmd_is_not_an_exception`.
- No Java files gives the no-files outcome even without PMD — `no_java`, `no_java_before_missing_pmd`.
- An unknown rule or category is unavailable — `unknown_rule`, `unknown_category`.
- With Java files but no PMD the engine is unavailable — `missing_pmd`.
- A ruleset file in place of a Java reference fails — `ruleset_path_refused`.

## run_pmd_with

- A listing error stops the run unchanged — `run_pmd_with_hands_pmd_the_files_the_rule_applies_to`.
- Requested paths restrict the list by whole components; no file under them gives the paths-specific no-files reason — `run_pmd_with_hands_pmd_the_files_the_rule_applies_to`.
- No applicable source gives no files without starting PMD — `run_pmd_with_hands_pmd_the_files_the_rule_applies_to`.
- The first kept path containing a comma fails before PMD starts — `run_pmd_with_hands_pmd_the_files_the_rule_applies_to`.
- Failure to write the temporary file list fails without an exit code and names the write error — `run_pmd_with_hands_pmd_the_files_the_rule_applies_to`.
- PMD receives only applicable paths in order, one per line, without `CLASSPATH`; the list disappears after the run — `run_pmd_with_hands_pmd_the_files_the_rule_applies_to`.
- A successful check returns the reported hits — `run_pmd_with_hands_pmd_the_files_the_rule_applies_to`.
- A missing engine or unknown check remains unavailable — `missing_pmd`, `unknown_rule`, `unknown_category`.

## unknown_ruleset

- An exact no-rules warning for any comma part returns that stderr line — `unknown_ruleset_is_pmd_words_about_a_part_of_the_check`.
- A cannot-load error naming a part followed by a colon returns the full line — `unknown_ruleset_is_pmd_words_about_a_part_of_the_check`.
- Prefixes, other references and unrelated diagnostics give no reason — `unknown_ruleset_is_pmd_words_about_a_part_of_the_check`.

## parse_pylint

- Matching JSON messages give relative paths, original lines and text and one-based columns even on nonzero exit — `parse_pylint_reads_the_checks_messages`.
- A null line or column stays absent — `parse_pylint_reads_the_checks_messages`.
- A column of `u32::MAX`, which has no one-based column in `u32`, gives no column — `parse_pylint_reads_the_checks_messages`.
- An empty report or another message ID gives no hits — `parse_pylint_reads_the_checks_messages`.
- `Command line` messages and files outside the folder give no hits — `parse_pylint_reads_the_checks_messages`.
- Invalid report output, including the no-files notice, fails with the start of the output — `parse_pylint_reads_the_checks_messages`.

## PYLINT

- The command passes `--ignore=CVS`, `--ignore-patterns=^\.#` and `--ignore-paths=` after its fixed options, so no pylint config can hide a file from the check — `the_command_runs_one_message_as_json2_over_the_folder`, `the_command_is_narrowed_to_the_paths_given`.
- With real pylint, a config's `ignore`, `ignore-paths` or `ignore-patterns` still reports the file — `pylint_rule_reports_findings_clean_config_and_absence`.

## pylint_reads

- An explicit config blocks discovery; no candidates also gives an empty list — `pylint_reads_lists_the_configs_pylint_reads`.
- A local `pylintrc` takes priority over `.pylintrc` even when empty — `pylint_reads_lists_the_configs_pylint_reads`.
- Each local rc name is followed by its `.toml` variant, which stops discovery only with a `tool.pylint` key — `pylint_reads_lists_the_configs_pylint_reads`.
- A `pyproject.toml` without `tool.pylint` stays listed as discovery continues — `pylint_reads_lists_the_configs_pylint_reads`.
- Malformed TOML stays listed without ending discovery — `pylint_reads_lists_the_configs_pylint_reads`.
- On Windows the listed config path renders with one separator per part (a name joined with '/' fails): the home `.config/pylintrc` (pylint_reads.rs:61); Windows only — `pylint_reads_lists_the_configs_pylint_reads`.
- `setup.cfg` then `tox.ini` count when a section starts with `pylint.`; unrelated sections allow fallback — `pylint_reads_lists_the_configs_pylint_reads`.
- A trimmed `[pylint]` section alone also ends discovery — `pylint_reads_lists_the_configs_pylint_reads`.
- A package with `__init__.py` admits a parent rc before a parent project file; a non-package does not — `pylint_reads_lists_the_configs_pylint_reads`.
- Parent package rc files count even when their TOML lacks `tool.pylint` — `pylint_reads_lists_the_configs_pylint_reads`.
- Project discovery includes the repository top but not its parent — `pylint_reads_lists_the_configs_pylint_reads`.
- Only the nearest project file is considered even when it has no pylint settings — `pylint_reads_lists_the_configs_pylint_reads`.
- A readable `PYLINTRC` wins over home files; a missing target permits home fallback — `pylint_reads_lists_the_configs_pylint_reads`.
- Home `.pylintrc` precedes `.config/pylintrc` when both exist — `pylint_reads_lists_the_configs_pylint_reads`.
- `/root` is skipped and `/etc/pylintrc` is the last fallback — `pylint_reads_lists_the_configs_pylint_reads`.
- An unset home or literal `~` contributes no home files — `pylint_reads_lists_the_configs_pylint_reads`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `pylint_reads_lists_the_configs_pylint_reads`.
- An unreadable PYLINTRC written with '/' two folders deep names the file in its why with one separator per OS — `pylint_reads_pylintrc_nested_unreadable`.

## pylint_refusal

- A current ID has an uppercase C, R, W, E, F or I and four ASCII digits; a removed but unrenamed ID also passes — `pylint_refusal_refuses_what_is_not_a_current_message_id`.
- Empty checks, symbols, categories, checker names and lists are refused — `pylint_refusal_refuses_what_is_not_a_current_message_id`.
- Lowercase or unknown initials and three or five digits are refused — `pylint_refusal_refuses_what_is_not_a_current_message_id`.
- An old ID is refused with its replacement or both alternatives — `pylint_refusal_refuses_what_is_not_a_current_message_id`.

## unknown_message

- W0012 or R0022 quoting the exact check returns the diagnostic text — `unknown_message_is_pylints_words_about_the_check`.
- Another quoted value or a prefix of the value does not match — `unknown_message_is_pylints_words_about_the_check`.
- Other IDs and non-JSON output give no reason — `unknown_message_is_pylints_words_about_the_check`.

## parse_ripgrep

- Each matching line gives one hit even for several submatches, with relative path, line, no column and `matches <check>:` text — `reads_matching_lines_or_rejects_the_answer`.
- One LF or CRLF is stripped without dropping trailing spaces — `reads_matching_lines_or_rejects_the_answer`, `drops_matches_only_for_the_file_marked_binary`.
- Lines without a terminator retain their last character — `reads_matching_lines_or_rejects_the_answer`.
- The excerpt stops at 200 characters, not bytes — `reads_matching_lines_or_rejects_the_answer`.
- Binary files contribute no hits even at offset zero; other files keep their order — `drops_matches_only_for_the_file_marked_binary`.
- A no-match report gives no hits — `reads_matching_lines_or_rejects_the_answer`.
- Search failure, invalid JSON or a malformed match gives a parse error — `reads_matching_lines_or_rejects_the_answer`.

## read_ripgrep_lines

- Exit 0 keeps the full line with terminator, relative path, number and every submatch in order — `reads_full_matching_lines`.
- Byte-encoded paths, lines and submatches decode to text — `reads_matching_lines_or_rejects_the_answer`, `reads_full_matching_lines`.
- Exit 1 with only a summary gives empty match and binary lists — `reads_full_matching_lines`.
- An exit other than 0 or 1 fails before reading records — `reads_full_matching_lines`.
- Non-UTF-8 stdout fails with the decoding error — `reads_full_matching_lines`.
- Empty lines are skipped — `reads_full_matching_lines`.
- A non-JSON line fails the report — `reads_matching_lines_or_rejects_the_answer`.
- Records other than matches and ends are ignored when their type is a string — `drops_matches_only_for_the_file_marked_binary`.
- A missing or non-string type is invalid — `reads_full_matching_lines`.
- A match without a readable path is invalid — `reads_matching_lines_or_rejects_the_answer`.
- A line number must be an unsigned integer from 0 through 4294967295 — `reads_full_matching_lines`.
- Unreadable line text or a missing or non-array submatch list is invalid — `reads_full_matching_lines`.
- An unreadable submatch fails with the offending record — `reads_full_matching_lines`.
- Invalid-record excerpts stop at 100 characters — `reads_full_matching_lines`.
- An end record needs a readable path even when it reports no binary data — `reads_full_matching_lines`.
- A null binary offset keeps matches; any non-null offset, including zero, removes earlier matches for that path only — `drops_matches_only_for_the_file_marked_binary`.
- Paths with a non-null binary offset are also listed as binary — `reads_full_matching_lines`.

## ripgrep_cmd

- `rg` runs in the given folder with JSON output and configuration disabled — `passes_pattern_and_paths_as_separate_arguments`.
- Only case-insensitive searches add `-i` — `passes_pattern_and_paths_as_separate_arguments`.
- The pattern follows `-e` and paths follow `--` as separate arguments even with spaces or leading dashes — `passes_pattern_and_paths_as_separate_arguments`.

## ripgrep_params

- No parameters or either boolean value for `ignore_case` passes — `takes_only_an_optional_boolean_ignore_case`.
- A non-boolean `ignore_case` fails naming that parameter — `takes_only_an_optional_boolean_ignore_case`.
- Any other parameter fails by name even alongside a valid one — `takes_only_an_optional_boolean_ignore_case`.

## ripgrep_text

- A lone text string passes unchanged — `reads_text_or_standard_base64`.
- Standard base64 with zero, one or two padding characters decodes as UTF-8 with replacement for invalid bytes — `reads_text_or_standard_base64`.
- Misplaced padding, incomplete groups, invalid digits or nonzero unused bits give no text — `reads_text_or_standard_base64`.
- More than two trailing padding characters give no text — `reads_text_or_standard_base64`.
- Missing data or a non-string text value gives no text — `reads_text_or_standard_base64`.
- Both keys together or a non-string bytes value give no text — `reads_text_or_standard_base64`.

## run_ripgrep

- Tracked and untracked files of any extension are eligible and binary matches are discarded — `run_ripgrep_rows`.
- The search is case-sensitive by default and `ignore_case` true admits uppercase matches — `ripgrep_without_ignore_case_does_not_match`, `ripgrep_ignore_case_true_matches`.
- Environment configuration cannot change the result — `ripgrep_ignores_the_environment_config`.
- A repository listing failure stops the search — `run_ripgrep_rows`.
- No source matching the rule gives the rule's no-files reason — `run_ripgrep_rows`.
- Requested paths further restrict applicable files and give a distinct no-files reason when none remain — `run_ripgrep_rows`.
- Paths are searched in sorted order and combined hits are sorted by path then line — `run_ripgrep_rows`.
- A failed search or unreadable batch stops the run without partial hits — `ripgrep_search_reads_each_batch_in_order`.

## cop_excludes

- An exact cop header selects its block through the next blank line; only consecutive `  - ` entries under `  Exclude:` count, preserving quotes and order — `cop_excludes_reads_one_cops_exclude_entries_as_printed`.
- Missing blocks, suffix-only names, missing exclusions and other lists give no entries — `cop_excludes_reads_one_cops_exclude_entries_as_printed`.

## inspected_files

- All inspected paths appear in report order, including clean files and files with syntax errors — `inspected_files_lists_every_file_of_the_report_in_order`.
- An empty file list or invalid report gives no paths — `inspected_files_lists_every_file_of_the_report_in_order`.

## is_rubocop_file

- Exact basenames `Gemfile` and `Rakefile` qualify without extensions — `is_rubocop_file_cases`.
- Extensions `rb`, `rake`, `gemspec` and `ru` qualify; unrelated files do not — `is_rubocop_file_cases`.
- Case variants of those names or extensions do not qualify — `is_rubocop_file_cases`.

## left_out

- The first applicable stock file absent from the inspection is returned — `left_out_names_the_first_stock_file_in_scope_the_check_run_missed`.
- Complete coverage, extra inspected files or omissions outside rule paths give no missing file — `left_out_names_the_first_stock_file_in_scope_the_check_run_missed`.
- Requested paths restrict omissions to whole path components, not partial prefixes — `left_out_names_the_first_stock_file_in_scope_the_check_run_missed`.
- Empty lines in the stock list do not count as files — `left_out_names_the_first_stock_file_in_scope_the_check_run_missed`.

## parse_rubocop

- Exit 0 with a clean report gives no hits — `parse_rubocop_reads_the_checked_cops_offenses_or_refuses_the_output`.
- Exit 1 keeps offenses of any listed cop in output order with relative path, start line, column and message — `parse_rubocop_reads_the_checked_cops_offenses_or_refuses_the_output`.
- Files outside the folder and other cops' nonfatal offenses are skipped — `parse_rubocop_reads_the_checked_cops_offenses_or_refuses_the_output`.
- A fatal offense is a hit for a selected cop but fails with file and message for another cop — `parse_rubocop_reads_the_checked_cops_offenses_or_refuses_the_output`.
- Other exits and signals fail with the status and output even when a report exists — `parse_rubocop_reads_the_checked_cops_offenses_or_refuses_the_output`.
- An invalid report fails quoting the output — `parse_rubocop_reads_the_checked_cops_offenses_or_refuses_the_output`.

## rows

- The test data supplies expected commands, outcomes and character counts for configured and narrowed checks, exclusions, no files, unknown cops and probe failures — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.

## rubocop_args

- Both platforms disable caching, select JSON and ignore disable comments — `rubocop_args_per_platform`.
- Only non-Windows commands include `--no-server` — `rubocop_args_per_platform`.

## rubocop_probe

- The probe uses the supplied arguments and folder with options cleared and proxy set, without counting check characters — `rubocop_probe_runs_rubocop_in_the_folder_and_reads_its_stdout`.
- Exit 0 returns stdout despite stderr — `rubocop_probe_runs_rubocop_in_the_folder_and_reads_its_stdout`.
- A nonzero exit fails with the status and stderr — `rubocop_probe_runs_rubocop_in_the_folder_and_reads_its_stdout`.
- A signal fails with no status and the captured stderr — `rubocop_probe_runs_rubocop_in_the_folder_and_reads_its_stdout`.
- Invalid UTF-8 in the selected stream becomes replacement text — `rubocop_probe_runs_rubocop_in_the_folder_and_reads_its_stdout`.
- A missing executable gives not on PATH — `rubocop_probe_runs_rubocop_in_the_folder_and_reads_its_stdout`.
- Other process errors fail with no exit code — `rubocop_probe_runs_rubocop_in_the_folder_and_reads_its_stdout`.

## rubocop_reads

- A readable explicit config alone is listed — `rubocop_reads_lists_applicable_configs`.
- A missing explicit config yields no paths without discovery — `rubocop_reads_lists_applicable_configs`.
- Without a config, each file directory contributes its nearest nested `.rubocop.yml` alongside the first project or user config, in sorted order — `rubocop_reads_lists_applicable_configs`.
- Multiple directories selecting the same config contribute it once — `rubocop_reads_lists_applicable_configs`.
- The outermost `Gemfile` sets the project boundary, falling back to the outermost `gems.rb` only when no `Gemfile` exists — `rubocop_reads_lists_applicable_configs`.
- On Windows the listed config path renders with one separator per part (a name joined with '/' fails): the project `.config/.rubocop.yml` and `.config/rubocop/config.yml` (rubocop_reads.rs:26) and the default user config (:29-31); Windows only — `rubocop_reads_lists_applicable_configs`.
- Project lookup stops at the project root and admits its `.config/.rubocop.yml` or `.config/rubocop/config.yml` — `rubocop_reads_lists_applicable_configs`.
- Home `.rubocop.yml` wins over the XDG config; no candidate gives no paths — `rubocop_reads_lists_applicable_configs`.
- Without `XDG_CONFIG_HOME` the user config directory defaults to `.config` under home — `rubocop_reads_lists_applicable_configs`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `rubocop_reads_lists_applicable_configs`.
- An unreadable explicit config two or more folders deep names the file in its why with one separator per OS — `rubocop_reads_explicit_config_nested_unreadable`.
- An unreadable .rubocop.yml two folders below the rule folder names the file in its why with one separator per OS — `rubocop_reads_ancestor_nested_unreadable`.

## rubocop_refusal

- One or more comma-separated cop names pass with two or more slash-separated, capitalized ASCII alphanumeric segments — `rubocop_refusal_refuses_any_part_that_is_not_a_full_cop_name`.
- Empty parts or segments, departments alone and lowercase initials are refused — `rubocop_refusal_refuses_any_part_that_is_not_a_full_cop_name`.
- Whitespace, options and wildcards are refused with the offending part — `rubocop_refusal_refuses_any_part_that_is_not_a_full_cop_name`.

## run_rubocop_with

- The check takes paths in batches and compares inspected files across batches with the stock list — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- Hits come back in batch order — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- A readable `.rubocop` options file fails before any command — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- Only the check contributes output characters; the check and debug probe both receive the explicit config — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- An unknown cop stops the check without probes — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- A failed debug probe stops the run with its status and stderr — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- A todo file naming a selected cop fails with file, line and cop — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- No exclusions skip the stock cop comparison; stock exclusions pass and an extra exclusion fails naming it and the cop — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- Failure to obtain the stock cop settings or stock file list stops the run — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- A stock target omitted inside the requested scope fails; omissions elsewhere do not — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- No applicable inspected file gives distinct no-files reasons with and without requested paths — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`.
- Passing probes preserve the check's hits or clean result — `run_rubocop_with_runs_the_check_then_the_probes_and_stops_at_the_first_that_decides`, `rubocop_rule_reports_findings_clean_todo_and_absence`.
- For a rule with no config, a subfolder `.rubocop.yml` whose Exclude goes beyond stock, or whose todo file names the cop, fails the rule naming that `.rubocop.yml` (SPEC-engines-common, No silencer is honoured unseen: RuboCop) — `rubocop_rule_reports_findings_clean_todo_and_absence`.

## subfolder_configs

- Each inspected file the rule covers, within the given paths, gives its nearest `.rubocop.yml` folder strictly below the rule folder — `subfolder_configs_returns_the_nearest_config_folders_in_scope_once_in_order`.
- The folders are sorted and given once each — `subfolder_configs_returns_the_nearest_config_folders_in_scope_once_in_order`.
- The rule folder's own config is not one — `subfolder_configs_returns_the_nearest_config_folders_in_scope_once_in_order`.
- A config folder two folders below the rule folder is returned with one separator per OS — `subfolder_configs_nested_separators`.

## todo_why

- A referenced `.rubocop_todo.yml` containing any listed cop gives the path, cop and one-based line — `todo_why_names_the_todo_file_line_and_cop`.
- A mention only in a comment still counts — `todo_why_names_the_todo_file_line_and_cop`.
- No todo reference, unreadable text or only other cops gives no reason — `todo_why_names_the_todo_file_line_and_cop`.
- Among several matches the first file, then first line, then first listed cop wins — `todo_why_names_the_todo_file_line_and_cop`.

## unrecognized_cop

- The trimmed stderr diagnostic naming any comma-separated cop followed by a period is returned — `unrecognized_cop_finds_the_line_naming_a_cop_of_the_check`.
- A prefix, another cop or empty stderr gives no reason — `unrecognized_cop_finds_the_line_naming_a_cop_of_the_check`.

## with_rubocop_env

- Empty `RUBOCOP_OPTS` and both cases of empty `no_proxy` follow any existing environment — `with_rubocop_env_adds_the_empty_options_and_the_dead_proxy`.
- Both cases of HTTP and HTTPS proxy point to `http://127.0.0.1:9` without changing program, arguments or folder — `with_rubocop_env_adds_the_empty_options_and_the_dead_proxy`.

## coded_hits

- A JSON array gives code and hit pairs in output order even on exit 1, with folder-relative path, row, column and message — `coded_hits_reads_codes_in_order_and_drops_unusable_diagnostics`.
- An empty array gives no pairs — `a_clean_run_has_no_hits`.
- A null code drops only that diagnostic — `a_null_code_diagnostic_matches_no_check_and_does_not_fail_the_run`.
- An omitted code drops that diagnostic — `coded_hits_reads_codes_in_order_and_drops_unusable_diagnostics`.
- A file outside the rule folder gives no pair — `coded_hits_reads_codes_in_order_and_drops_unusable_diagnostics`.
- Invalid JSON gives a parse error quoting stderr — `coded_hits_reads_codes_in_order_and_drops_unusable_diagnostics`.
- With empty stderr the error quotes at most the first 200 bytes of stdout — `with_stderr_empty_the_error_quotes_the_first_200_bytes_of_stdout`.
- A non-array or a malformed diagnostic invalidates the whole answer — `coded_hits_reads_codes_in_order_and_drops_unusable_diagnostics`.

## completed_findings

- A completed run returns its findings — `completed_findings_rows`.
- A clean run returns a present empty list — `completed_findings_rows`.
- A no-files run gives no list — `completed_findings_rows`.
- An unavailable rule gives no list — `completed_findings_rows`.
- A failed rule gives no list — `completed_findings_rows`.
- No matching rule gives no list — `completed_findings_rows`.

## glob_paths

- Without a glob the result is empty and no command runs — `glob_paths_keeps_unique_selected_paths_in_hit_order`.
- A per-file glob suppresses ALL for that glob while checking its selectors; a selected path that disappears counts as a match — `silenced_by_settings_counts_only_hits_attributed_to_applicable_settings`.
- A path still present in the glob run does not match — `glob_paths_keeps_unique_selected_paths_in_hit_order`.
- A hit outside the silencer's selectors contributes no path — `glob_paths_keeps_unique_selected_paths_in_hit_order`.
- Repeated matching paths appear once in first-hit order — `glob_paths_keeps_unique_selected_paths_in_hit_order`.
- A failed glob run returns the stop reason — `glob_paths_keeps_unique_selected_paths_in_hit_order`.
- Unreadable glob output returns the parse reason — `group_silenced_reports_the_run_or_first_glob_failure`.

## is_ruff_file

- Python scripts, stubs and notebooks with extensions py, pyi and ipynb qualify — `is_ruff_file_cases`.
- The exact name pyproject.toml qualifies at any depth — `is_ruff_file_cases`.
- Other extensions, backups and differently cased project names do not qualify — `is_ruff_file_cases`.
- An extensionless name does not qualify — `is_ruff_file_cases`.

## missing_of

- An unreported selected hit in scope gives the rule, code and path with project attribution allowed when project settings win — `missing_of_keeps_only_unreported_selected_hits`.
- A finding with the same path, line, column and message excludes the hit — `missing_of_keeps_only_unreported_selected_hits`.
- A difference in any one of those four fields leaves the hit missing — `missing_of_keeps_only_unreported_selected_hits`.
- A code outside the rule's selection is omitted — `missing_of_keeps_only_unreported_selected_hits`.
- The project rule leaves codes selected by Tao to Tao — `missing_of_keeps_only_unreported_selected_hits`.
- A hit outside the requested paths is omitted — `missing_of_keeps_only_unreported_selected_hits`.
- A requested file or a file under a requested folder stays eligible — `missing_of_keeps_only_unreported_selected_hits`.
- A file outside the rule's own scope is omitted — `missing_of_keeps_only_unreported_selected_hits`.
- With Tao preference only the project rule still allows project attribution — `missing_of_keeps_only_unreported_selected_hits`.

## parse_ruff

- An exact check keeps only its own diagnostics with their reported locations and messages — `only_the_checked_rule_becomes_a_hit`, `the_other_rule_is_read_when_it_is_the_check`, `ruff_reports_e711_but_not_other_rules_or_clean_lines`.
- A prefix keeps matching codes in output order — `d1_ruff_prefix_keeps_both_captured_hits_in_order`, `d1_ruff_prefix_finds_both_real_diagnostics`, `d1_ruff_f4_selects_only_f401`, `d1_ruff_e71_selects_only_e711`.
- Comma-separated prefixes select the union in output order — `d1_ruff_comma_separated_prefixes_select_both`.
- ALL keeps all coded diagnostics in order — `d1_ruff_all_selects_all_coded_diagnostics_in_order`.
- An empty list part adds no hits — `d1_ruff_empty_list_part_selects_nothing`.
- A neighbouring code does not match — `d1_ruff_e712_does_not_select_e711`.
- A clean array yields no hits — `a_clean_run_has_no_hits`.
- A null code never matches, even under ALL, and does not discard later hits — `d1_ruff_null_code_is_not_selected_by_all_or_prefix`, `a_null_code_diagnostic_matches_no_check_and_does_not_fail_the_run`.
- Diagnostics outside the rule folder are omitted — `a_diagnostic_in_a_file_outside_the_folder_is_not_a_hit`.
- Invalid output gives a parse error quoting stderr — `stdout_that_is_not_json_quotes_stderr`.
- With empty stderr the error quotes the first 200 bytes of stdout at most — `with_stderr_empty_the_error_quotes_the_first_200_bytes_of_stdout`.
- A remap warning for a selected old code fails even on a clean exit — `d1_ruff_remapped_check_is_an_error`.
- A remap warning for an unselected code leaves the hits intact — `d1_ruff_unselected_or_incomplete_remaps_leave_hits_intact`.
- A remap line without a complete backticked code is ignored — `d1_ruff_unselected_or_incomplete_remaps_leave_hits_intact`.

## project_settings_of

- Plain settings retain their path, selected codes and one project ignore per selector with its file and setting — `project_settings_of_reads_chain`.
- A pyproject supplies only its tool.ruff settings — `project_settings_of_reads_chain`.
- Empty settings supply neither selectors nor silencers — `project_settings_of_reads_chain`.
- A relative extend starts at the declaring file's folder and lists the nearer file first — `project_settings_of_reads_chain`.
- Inherited selectors precede extend-select additions — `project_settings_of_reads_chain`.
- Within a file lint.select replaces the top-level selection before lint.extend-select adds to it — `project_settings_of_reads_chain`.
- An inherited per-file ignore retains its declaring file, glob and selectors — `project_settings_of_reads_chain`, `extended_project_glob_resolves_from_the_run_folder`.
- Both top-level and lint silencers include extend-ignore and extend-per-file-ignores, nearer files first — `project_settings_of_reads_chain`.
- Wrong-shaped selector and silencer values and non-string list members contribute no selectors — `project_settings_of_reads_chain`.
- Revisiting a path fails with the repeated settings path — `project_settings_of_reads_chain`.
- Every chain path is folded by its names, with no link resolved: a `.` is dropped, a `..` removes the name before it, and a `..` at the root is dropped. The folded path is the file read, the settings' own path, the one listed in the chain and the one named in errors — `project_settings_of_reads_the_folded_extend`, `project_settings_of_detects_parent_dir_cycle`.
- A path that reaches itself through `.` or `..` is a revisit, named by its folded path — `project_settings_of_detects_parent_dir_cycle`.
- An unreadable chain member fails with its path and read error — `project_settings_of_reads_chain`.
- Malformed TOML fails with its path and parser error — `project_settings_of_reads_chain`.
- A non-string extend fails naming the declaring file — `project_settings_of_reads_chain`.

## ruff_answered

- Selected records contribute their raw character counts including internal spacing but not array separators — `ruff_answered_counts_records`.
- A Unicode character counts once, not once per byte — `ruff_answered_counts_records`.
- Unselected records and null codes contribute nothing — `ruff_answered_counts_records`.
- An unreadable array contributes zero — `ruff_answered_counts_records`.
- A malformed record stops the count at the preceding total — `ruff_answered_counts_records`.
- Overlapping checks count a matching record only once — `ruff_answered_counts_records`.

## ruff_folders

- Empty input gives no folders — `ruff_folders_cases`.
- A named folder stays itself — `ruff_folders_cases`.
- A nested file contributes its parent — `ruff_folders_cases`.
- A top-level file contributes dot and subsumes every other folder — `ruff_folders_cases`.
- Repeated folders appear once in first-seen order — `ruff_folders_cases`.
- A parent subsumes descendants even when given later, but not a sibling sharing its prefix — `ruff_folders_cases`.

## ruff_merge_of

- Each settings file, the discovered one included, is read once per merge, even when chains share a file or a stripped copy is made — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- A chain file that is there but cannot be read as text records `<file>: cctao cannot read it: <error>; exceptions go in the rule file` against its settings path; a missing extend or a malformed file records nothing — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- The merge records the preference, discovered settings path, selectors and Tao checks — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- Without a rule folder there are no discovered or loaded files — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- A rule-specific config takes precedence over the discovered file — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- Each distinct settings path appears once in first-use order, even when shared by project and Tao rules — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- Other engines contribute neither settings nor checks — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- The project rule does not contribute a Tao check — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- Tao ignores remain effective under either preference — `merge_project_preference`, `merge_tao_preference`.
- A failed settings read stays attached to its path without a stripped copy — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- With Tao preference a file used by a Tao check and containing silencers gets a stripped copy — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- Project preference without silencers produces no copy — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- With project preference even settings with silencers get no copy — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- With Tao preference a project-only file or a file without silencers gets no copy — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.
- A copy failure stays attached to the affected path — `ruff_merge_of_reads_the_found_settings_and_copies_only_when_needed`.

## ruff_project_fixed

- A project finding loses the code before the first space and gains it in the fix in place of <code>, preserving rule and raw count — `ruff_project_fixed_rewrites_only_the_project_finding`.
- A finding for any other rule stays unchanged — `ruff_project_fixed_rewrites_only_the_project_finding`.
- A project message without a space stays unchanged — `ruff_project_fixed_rewrites_only_the_project_finding`.
- A project outcome other than findings stays unchanged — `ruff_project_fixed_rewrites_only_the_project_finding`.

## ruff_project_rule_read

- Project selectors become a comma-separated check in order — `ruff_project_rule_read_rows`.
- The rule is an unrestricted Ruff quality warning named ruff-project with a code placeholder in its fix, independent of rule-specific configs — `ruff_project_rule_uses_only_the_discovered_project_selectors`.
- No settings file gives no rule — `ruff_project_rule_read_rows`.
- No settings within the repository boundary gives no rule — `rule_file_below_top_searches_up_to_repo_top`.
- A settings file with no selectors gives no rule — `ruff_project_rule_read_rows`.
- A missing rule folder fails naming the folder and reason — `ruff_project_rule_read_reports_a_missing_rule_folder`.
- An unreadable settings chain returns an error naming the failing file — `ruff_project_rule_read_rows`.
- If the repository root cannot be resolved, the supplied path bounds discovery — `ruff_project_rule_read_rows`.

## ruff_reads

- No settings in scope gives no paths; files above the top or below the rule folder do not count — `ruff_reads_only_the_pinned_settings_chain`.
- A qualifying ancestor pyproject counts — `ruff_reads_only_the_pinned_settings_chain`.
- An explicit config replaces the discovered settings path — `ruff_reads_only_the_pinned_settings_chain`.
- The walk stops at a nearer settings file that is there but cannot be read, and fails the reads list — `ruff_reads_stops_at_unreadable_nearer_settings`.
- The chosen file precedes its extended files — `ruff_reads_only_the_pinned_settings_chain`.
- A missing extended file leaves only the successfully read prefix — `ruff_reads_only_the_pinned_settings_chain`.
- A readable file that fails to parse still counts as read — `ruff_reads_only_the_pinned_settings_chain`.

## ruff_refusal

- ALL, uppercase ASCII prefixes and codes with trailing digits are accepted alone or in lists — `codes_prefixes_and_all_are_not_refused`.
- An empty check is refused — `an_empty_check_is_refused`.
- Lowercase letters are refused — `lowercase_is_refused`.
- Leading spaces are not trimmed away — `a_leading_space_is_refused`.
- A dash is refused — `a_dash_is_refused`.
- Linter names and categories are refused — `a_linter_name_is_refused`, `a_category_is_refused`.
- Digits before letters are refused — `digits_before_letters_are_refused`.
- The refusal identifies the check and its first invalid part — `the_first_bad_part_of_a_list_is_named`.
- An empty part inside a nonempty list is refused — `the_first_bad_part_of_a_list_is_named`.

## ruff_run_completed

- Even an empty findings list counts as a completed Ruff run — `ruff_run_completed_rows`.
- One completed Ruff run suffices despite another failure — `ruff_run_completed_rows`.
- No runs or only other engines gives false — `ruff_run_completed_rows`.
- An unavailable Ruff run does not count — `ruff_run_completed_rows`.
- A failed Ruff run does not count — `ruff_run_completed_rows`.
- A no-files Ruff run does not count — `ruff_run_completed_rows`.
- A Ruff run with nonempty findings counts as completed — `ruff_run_completed_rows`.

## ruff_selects

- An exact code selects itself but not its neighbour — `an_exact_code_selects_itself_and_not_its_neighbour`.
- A prefix selects only codes that start with it — `a_prefix_selects_the_codes_it_starts`, `a_prefix_does_not_select_other_codes`.
- ALL selects any code even inside a list — `all_selects_anything`.
- Any matching comma-separated part suffices — `any_part_of_a_list_selects`.
- An empty check or empty part selects nothing — `an_empty_part_selects_nothing`.
- Spaces in a part remain significant — `a_part_is_not_trimmed`.

## ruff_settings_file

- A local Ruff settings file is returned — `settings_discovery_and_deeper_file_not_read`.
- Discovery skips an unrelated pyproject and reaches the top directory — `a_pyproject_without_ruff_gives_the_top_ruff_toml`.
- A nearer unreadable file wins over a readable ancestor — `ruff_settings_file_prefers_an_unreadable_nearer_file`.
- No match through the repository top gives no path even when its parent has settings — `rule_file_below_top_searches_up_to_repo_top`.

## ruff_settings_file_in

- The nearest qualifying folder wins — `ruff_settings_file_in_finds_nearest_by_precedence`.
- Within one folder .ruff.toml precedes ruff.toml, which precedes pyproject.toml — `ruff_settings_file_in_finds_nearest_by_precedence`.
- A lint subtable alone qualifies a pyproject — `ruff_settings_file_in_finds_nearest_by_precedence`.
- A pyproject without Ruff settings is skipped — `ruff_settings_file_in_finds_nearest_by_precedence`.
- A name that is not a folder counts as absent, as `config_missing` says — `ruff_settings_file_in_finds_nearest_by_precedence`.
- A readable but malformed pyproject is skipped — `ruff_settings_file_in_finds_nearest_by_precedence`.
- Standalone Ruff files qualify even with malformed TOML — `ruff_settings_file_in_finds_nearest_by_precedence`.
- Missing files and directories are skipped — `ruff_settings_file_in_finds_nearest_by_precedence`.
- Other read failures retain the candidate, including an unreadable pyproject — `ruff_settings_file_in_finds_nearest_by_precedence`.
- The top is included but its parent is not; no candidate gives no path — `ruff_settings_file_in_finds_nearest_by_precedence`.
- Outside the top only the starting folder is searched — `ruff_settings_file_in_finds_nearest_by_precedence`.

## ruff_settings_passed

- Completed Ruff checks contribute their explicit or discovered settings once per path in rule order — `ruff_settings_passed_rows`.
- Isolated checks contribute no file — `ruff_settings_passed_rows`.
- Unavailable checks contribute no file — `ruff_settings_passed_rows`.
- No-files checks contribute no file — `ruff_settings_passed_rows`.
- Failed or absent runs contribute no file — `ruff_settings_passed_rows`.
- Completed non-Ruff checks contribute no file — `ruff_settings_passed_rows`.
- An unresolved rule folder returns a resolution error — `ruff_settings_passed_rows`.
- A repository path that is not canonical is resolved before it limits the search, so the settings path returned is canonical — `ruff_settings_passed_rows`.
- An unresolved repository root leaves the supplied path as the search limit — `ruff_settings_passed_rows`.

## ruff_settings_verdict

- A successful settings check returns Accepted — `ruff_settings_verdict_reads_result_and_runs_in_settings_folder`.
- A rejected file returns Rejected with Ruff's reason — `ruff_settings_verdict_reads_result_and_runs_in_settings_folder`.
- A check that cannot run returns NotRun with the reason — `ruff_settings_verdict_reads_result_and_runs_in_settings_folder`.

## ruff_settings_verdict_with

- Ruff checks dot in the settings folder with the named config, show-settings and no cache — `ruff_settings_verdict_reads_result_and_runs_in_settings_folder`.
- On Windows, `--config` carries the settings path without the verbatim disk prefix — `ruff_settings_verdict_with_strips_verbatim_disk_from_config` (Windows).
- Exit zero accepts the settings — `ruff_settings_verdict_reads_result_and_runs_in_settings_folder`.
- Nonzero exit rejects with trimmed stderr — `ruff_settings_verdict_reads_result_and_runs_in_settings_folder`.
- Empty stderr falls back to trimmed stdout — `ruff_settings_verdict_reads_result_and_runs_in_settings_folder`.
- Output without an exit code counts as rejection — `ruff_settings_verdict_reads_result_and_runs_in_settings_folder`.
- A spawn failure gives NotRun with the reason — `ruff_settings_verdict_reads_result_and_runs_in_settings_folder`.

## ruff_table

- A standalone file supplies its whole table — `ruff_table_reads_the_correct_table`.
- A pyproject supplies only tool.ruff, including when only its lint subtable is declared — `ruff_table_reads_the_correct_table`.
- A missing or non-table tool gives no settings — `ruff_table_reads_the_correct_table`.
- A missing or non-table ruff under tool gives no settings — `ruff_table_reads_the_correct_table`.
- Invalid TOML gives a parse error — `ruff_table_reads_the_correct_table`, `stripped_copy_write`.

## ruff_targets

- A whole-folder run in the rule folder keeps dot — `ruff_targets_narrows_and_rebases_operands`.
- From a parent directory the whole-folder operand names the rule folder relative to that directory — `ruff_targets_narrows_and_rebases_operands`.
- The command keeps `--force-exclude` and returns narrowed folders separately in order, relative to the working directory for batching — `ruff_targets_narrows_and_rebases_operands`.
- Across drives the operand is the absolute rule folder — `run_ruff_merged_runs_cross_drive_with_slashless_globs_from_the_absolute_base`.

## ruff_unmerged

- An unmerged check fails without looking up or running Ruff, with no exit code and a reason requiring the settings merge — `the_entry_refuses_to_run_without_the_merge`.

## rule_settings_file

- A rule config is relative to the rule folder, folded by its names, and overrides discovery — `rule_settings_file_rows`.
- The rule folder it is given is already absolute: each caller passes the folder engines' rule_folder resolved through Files::resolve_dir before any run, so nothing is made absolute against a working folder — `rule_settings_file_rows`, `ruff_settings_passed_rows`, `a_relative_folder_is_joined_to_the_repo_and_made_canonical`.
- Without a rule config the discovered file wins — `rule_settings_file_rows`.
- With neither source the run has no settings file — `rule_settings_file_rows`.

## settings_not_read

- Only nested settings are listed, relative to the rule folder, excluding a rule's own config — `settings_not_read_lists_nested_settings_not_used_by_any_rule`.
- An unused nested ruff.toml is reported — `settings_discovery_and_deeper_file_not_read`.
- An unused nested .ruff.toml is reported — `settings_not_read_lists_nested_settings_not_used_by_any_rule`.
- A nested pyproject with Ruff settings is reported when unused — `settings_not_read_lists_nested_settings_not_used_by_any_rule`.
- A valid unrelated pyproject is omitted — `settings_not_read_lists_nested_settings_not_used_by_any_rule`.
- A malformed pyproject is included — `settings_not_read_lists_nested_settings_not_used_by_any_rule`.
- An unreadable pyproject is included — `settings_not_read_names_unreadable_pyproject`.
- A link to a regular file is listed by its link name — `settings_not_read_ignores_nonfiles_and_names_links_to_files`.
- Dangling links and links to folders are excluded — `settings_not_read_ignores_nonfiles_and_names_links_to_files`.
- An unresolved or redirected parent excludes its files — `settings_not_read_file_states`.
- Every resolved member of a successful settings chain is excluded, including aliases — `settings_not_read_file_states`.
- A broken chain excludes only its initial resolved settings file — `settings_not_read_file_states`.
- An unresolved file identity cannot establish that a candidate was read — `settings_not_read_file_states`.
- Unread paths are returned in sorted order — `settings_not_read_lists_nested_settings_not_used_by_any_rule`.
- Failure to resolve the rule folder returns the folder error — `settings_not_read_file_states`.
- Failure to resolve the repository root leaves the supplied path as the search limit — `settings_not_read_file_states`.
- A failed Git listing names the folder and includes stderr — `settings_not_read_reports_git_listing_failure`.
- No repository listing gives a folder-specific error without stderr — `settings_not_read_reports_git_listing_failure`.
- A deeper .ruff.toml, ruff.toml or pyproject.toml whose look fails for a reason other than nothing being there counts as there and is listed as not read (ADR 0133) — `settings_not_read_file_states`.

## silenced_by_settings

- Project preference reports project and Tao suppressions with their file, setting, entry, rule and count — `merge_project_preference`.
- Tao preference excludes project suppressions for Tao checks but retains them for the project rule — `merge_tao_preference`.
- A project-only ignore counts only when the project rule participates — `project_ignore_counts_only_with_project_rule`.
- An inherited project glob matches from the run folder and names the declaring file — `extended_project_glob_resolves_from_the_run_folder`.
- A relative Tao glob matches from the rule folder and is reported as written under either preference — `subfolder_tao_glob_with_project_settings`, `subfolder_tao_glob_with_extended_tao_settings`.
- Without applicable settings the result is empty — `rule_file_below_top_searches_up_to_repo_top`.
- A path restriction limits the reported suppressions — `silenced_by_settings_counts_only_hits_attributed_to_applicable_settings`.
- Failure to resolve the folder or evaluate a settings group returns the error instead of partial counts — `silenced_by_settings_reports_failed_or_unreadable_runs`.

## silenced_by_settings_with

- A completed clean check can still have suppressed hits — `silenced_by_settings_counts_only_hits_attributed_to_applicable_settings`.
- With project preference project entries precede Tao entries — `silenced_by_settings_counts_only_hits_attributed_to_applicable_settings`.
- Tao preference excludes project ignores for a Tao check — `silenced_by_settings_counts_only_hits_attributed_to_applicable_settings`.
- Per-file attribution includes only matching hits — `silenced_by_settings_counts_only_hits_attributed_to_applicable_settings`, `extended_project_glob_resolves_from_the_run_folder`.
- No silencers gives no entries and no extra run — `silenced_by_settings_counts_only_hits_attributed_to_applicable_settings`.
- Other engines and incomplete checks do not participate — `silenced_by_settings_counts_only_hits_attributed_to_applicable_settings`.
- Checks sharing a settings path form one group; distinct paths and isolated checks form separate groups — `silenced_by_settings_counts_only_hits_attributed_to_applicable_settings`.
- Across groups all project entries precede Tao entries while preserving order within each source — `silenced_by_settings_counts_only_hits_attributed_to_applicable_settings`.
- An unresolved rule folder returns the resolution error — `silenced_by_settings_reports_failed_or_unreadable_runs`.
- An unresolved repository root leaves the supplied path as the search limit — `unresolved_repo_limits_settings_search_to_the_supplied_path`.
- Failure to launch a comparison returns the run reason — `silenced_by_settings_reports_failed_or_unreadable_runs`.
- Unreadable comparison output returns the parse reason — `silenced_by_settings_reports_failed_or_unreadable_runs`.
- A later group error discards earlier counts — `silenced_by_settings_reports_failed_or_unreadable_runs`.

## silenced_cmd

- No config gives an isolated, uncached JSON check with one comma-joined selection — `silenced_cmd_builds_the_isolated_or_configured_run`.
- A supplied config replaces isolation and the target is relative to the run folder — `silenced_cmd_builds_the_isolated_or_configured_run`.
- On Windows, `--config` carries the config path without the verbatim disk prefix — `silenced_cmd_strips_verbatim_disk_from_config` (Windows).
- A batch that fits gives one command with extra overrides after selection and before `--force-exclude` and narrowed operands — `silenced_cmd_builds_the_isolated_or_configured_run`.
- Longer target lists give one command per batch in order — `silenced_cmd_keeps_target_batch_order`.

## silenced_of

- The first covering silencer gets the hit, project before Tao when both apply — `silenced_of_attributes_missing_hits_in_silencer_and_rule_order`.
- Tao-only hits skip project silencers — `silenced_of_attributes_missing_hits_in_silencer_and_rule_order`.
- A different code does not trigger a glob check — `silenced_of_attributes_missing_hits_in_silencer_and_rule_order`.
- A per-file entry needs a matching path; an uncovered hit is omitted — `silenced_of_attributes_missing_hits_in_silencer_and_rule_order`.
- Repeated hits for one silencer and rule add to one count — `silenced_of_attributes_missing_hits_in_silencer_and_rule_order`.
- Entries follow silencer order then each rule's first hit — `silenced_of_attributes_missing_hits_in_silencer_and_rule_order`.
- Each entry names its source, project file or Tao rule file, setting, glob or ignored selector and rule — `silenced_of_attributes_missing_hits_in_silencer_and_rule_order`.

## silencer_args

- No silencers give no arguments — `silencer_args_forms_one_override`.
- Global ignores become the first star entry in one lint.extend-per-file-ignores override — `silencer_args_forms_one_override`.
- An explicit star merges with global ignores without duplicate selectors — `silencer_args_forms_one_override`.
- Per-file entries alone omit an unused star and quote embedded quotes in globs — `silencer_args_forms_one_override`.
- Repeated globs merge unique selectors in first-seen order without moving the glob — `silencer_args_forms_one_override`.
- An empty non-star selector list retains its glob with an empty array — `silencer_args_forms_one_override`.

## SilencerSource::name

- Project is reported as project — `name`.
- Tao is reported as tao — `name`.

## stop_text

- A missing program gives its name and the PATH reason — `stop_text_reports_the_reason`.
- A failed run gives its stderr — `stop_text_reports_the_reason`.
- NotAvailable returns its reason — `stop_text_reports_the_reason`.
- NoFiles returns its reason — `stop_text_reports_the_reason`.
- NoCargoProject returns its reason — `stop_text_reports_the_reason`.
- UnknownCheck returns the reported text — `stop_text_reports_the_reason`.
- NotListed returns the reported text — `stop_text_reports_the_reason`.

## StrippedCopy::drop

- Dropping a copy removes its temporary folder and all copied files — `stripped_copy_drop`.
- An already absent folder is harmless — `stripped_copy_drop`.
- Other removal failures are ignored — `stripped_copy_drop`.

## StrippedCopy::write

- Each chain member gets a numbered stripped file, with the first copy returned and extend pointing to the next copy — `stripped_copy_write`.
- A pyproject copy contains only Ruff settings and keeps non-silencing values — `stripped_copy_write`.
- Failure to create the temporary directory returns the creation error — `stripped_copy_write`.
- Each chain member's text comes from the merge's held texts and no file is read; a member with no held text returns `the ruff settings <file> were not read in this check` and cleans up the temporary folder — `stripped_copy_write`.
- Invalid settings return the file path and parse error and clean up the temporary folder — `stripped_copy_write`.
- Failure to write a copy returns the write error and attempts to remove the temporary folder — `stripped_copy_write`.
- An empty settings chain returns an error and leaves no temporary folder — `stripped_copy_write`.

## stripped_text

- Both top-level and lint tables lose ignore, extend-ignore, per-file-ignores and extend-per-file-ignores but retain other values — `stripped_text_preserves_settings_except_silencers`.
- A pyproject becomes a standalone Ruff table without unrelated settings — `stripped_text_preserves_settings_except_silencers`.
- A pyproject without Ruff settings starts with an empty table — `stripped_text_preserves_settings_except_silencers`.
- A supplied copy path replaces extend — `stripped_text_preserves_settings_except_silencers`.
- Without a copy path an existing extend is removed — `stripped_text_preserves_settings_except_silencers`.
- Invalid TOML returns a parse error — `stripped_text_preserves_settings_except_silencers`.

## tao_silencers

- Empty input produces no silencers — `tao_silencers_collects_and_deduplicates`.
- Other engines contribute no ignores — `tao_silencers_collects_and_deduplicates`.
- Each distinct global selector appears once in first-seen order before per-file entries — `tao_silencers_collects_and_deduplicates`.
- Each glob appears once with unique selectors combined across rules in first-seen order — `tao_silencers_collects_and_deduplicates`.
- Entries identify Tao and carry no project file — `tao_silencers_collects_and_deduplicates`.

## toml_quoted

- Empty text gives two double quotes — `quoted_basic_string`.
- Plain and Unicode text stay intact between double quotes — `quoted_basic_string`.
- Quotes and backslashes are escaped — `quoted_basic_string`.
- Newline, carriage return and tab use short escapes — `quoted_basic_string`.
- Other ASCII controls and DEL use four-digit uppercase Unicode escapes — `quoted_basic_string`.

## unknown_selector

- A matching cause line is returned trimmed — `the_cause_line_ruff_prints_is_that_line_trimmed`.
- The colon form in an invalid-value message also matches — `the_invalid_value_form_naming_the_check_is_found_too`.
- Any exact comma-separated part can match — `any_part_of_a_list_check_is_found`.
- Whitespace within a selector remains significant — `a_part_is_matched_untrimmed`.
- A different selector gives no match — `a_line_naming_another_selector_is_none`.
- A prefix alone does not match the reported selector — `a_selector_the_check_only_starts_with_is_none`.
- Unrelated stderr gives no match — `stderr_without_the_words_is_none`.
- Empty stderr gives no match — `empty_stderr_is_none`.
- When several lines match only the first is returned — `the_cause_line_ruff_prints_is_that_line_trimmed`.

## parse_sarif

- A valid log gives hits even on a nonzero exit — `any_exit_code_with_a_sarif_log_is_an_answer`.
- Each exact comma part selects its results in output order; a prefix does not — `each_comma_part_of_the_check_keeps_its_rule_in_output_order`, `a_rule_id_must_equal_a_part_not_start_it`.
- `ALL` keeps every identified in-folder result in order — `all_keeps_every_checked_rules_in_folder_hits_in_output_order`.
- Empty or omitted results give no hits — `an_empty_run_has_no_hits`, `a_run_with_no_results_key_has_no_hits`.
- A checked result outside the folder fails with the raw URI and folder — `a_checked_result_outside_the_folder_fails_naming_its_raw_uri`, `all_fails_for_the_first_checked_result_outside_the_folder`.
- Missing runs or invalid output fails quoting stdout or, when empty, stderr — `a_log_with_no_runs_key_is_a_parse_error_quoting_stdout`, `output_that_is_not_json_is_a_parse_error_quoting_stderr`.

## read_sarif

- Invalid stdout gives `NotALog` — `read_sarif_selects_results_and_distinguishes_failures`.
- Missing or empty results contribute nothing — `a_run_with_no_results_key_has_no_hits`, `an_empty_run_has_no_hits`.
- A missing `ruleId` falls back to `rule.id` in run order; missing message text becomes empty — `rule_id_falls_back_to_rule_dot_id_and_runs_are_read_in_order`.
- When both IDs exist `ruleId` wins — `read_sarif_selects_results_and_distinguishes_failures`.
- Exact comma parts or the whole check `ALL` select results, skipping unidentified ones — `each_comma_part_of_the_check_keeps_its_rule_in_output_order`, `all_keeps_every_checked_rules_in_folder_hits_in_output_order`.
- Only the first location supplies the relative path, start coordinates and associated message — `the_checked_rule_id_keeps_its_results_with_path_line_col_and_message`.
- No location gives no hit — `a_checked_rule_with_no_location_and_a_result_with_no_rule_id_are_skipped`.
- A first location without a physical artifact URI gives no hit even if a later location has one — `read_sarif_selects_results_and_distinguishes_failures`.
- A missing region leaves both coordinates absent; a missing column leaves the line intact — `a_result_with_no_region_has_no_line_and_no_col`, `rule_id_falls_back_to_rule_dot_id_and_runs_are_read_in_order`.
- Windows drive URIs match a verbatim folder regardless of drive-letter case — `windows_drive_uris_under_a_verbatim_folder_are_kept_in_order`.
- An outside checked URI gives `Unplaced`; an unchecked one is ignored — `read_sarif_selects_results_and_distinguishes_failures`.

## sarif_answered

- Matching `ruleId` or fallback `rule.id` counts raw result characters across runs, including comma checks and `ALL` — `sarif_answered_records`.
- Missing IDs, unmatched results and unreadable logs contribute zero — `sarif_answered_records`.
- An unreadable result stops counting but preserves the previous total — `sarif_answered_records`.

## sarif_path

- `file://` is stripped and relative paths stay relative — `a_file_uri_is_the_path_after_file_slash_slash`, `a_relative_uri_is_percent_decoded_and_stays_relative`.
- Two hexadecimal digits after `%` decode a byte in either case — `a_file_uri_is_percent_decoded`, `lowercase_hex_digits_decode`.
- Incomplete or invalid escapes stay literal — `a_percent_without_two_hex_digits_stays_as_it_is`.
- Decoded bytes form UTF-8 with replacement for invalid sequences — `percent_escapes_are_bytes_read_as_utf8`, `bytes_that_are_not_utf8_become_the_replacement_character`.
- Windows drive URIs normalize separators and parents after decoding; Unix keeps the leading slash — `sarif_paths_follow_the_requested_platform`.
- Windows leaves relative and four-slash share paths in decoded slash form — `sarif_paths_follow_the_requested_platform`.

## check

- The supplied minimum version applies to the named check alone and identifies it in the refusal — `rule_availability_checks_version_and_skips_missing_dependencies`.

## is_parse_failure

- Error codes 1000 through 1999 inclusive are parse failures — `is_parse_failure_matches_records`.
- Error codes below 1000 are not parse failures — `is_parse_failure_matches_records`.
- Codes from 2000 up and non-error levels even in range are not parse failures — `is_parse_failure_matches_records`.

## is_shell_shebang

- Only the first line can supply a shebang — `only_the_first_line_counts`.
- A 256-byte first line counts with or without a newline — `a_first_line_of_256_bytes_counts`, `a_head_of_256_bytes_with_no_newline_counts`.
- A 257-byte first line does not count with or without a newline — `a_first_line_of_257_bytes_does_not`, `a_head_of_257_bytes_with_no_newline_does_not`.
- `#!` followed by sh, bash, dash or ksh by basename qualifies with whitespace, arguments or CRLF — `the_shell_forms_are_shell_shebangs`.
- `env` skips flags and consumes a value for `-u`, `-C` and `-P` before checking the command — `the_shell_forms_are_shell_shebangs`, `other_shells_and_other_heads_are_not`.
- An unsupported interpreter, missing env command, empty input or non-shebang fails — `other_shells_and_other_heads_are_not`.
- A bare `#!` with no interpreter fails — `other_shells_and_other_heads_are_not`.

## parse_shellcheck

- Only the requested code gives hits with relative file, line, column and message — `only_the_checked_code_becomes_a_hit`, `another_code_is_read_when_it_is_the_check`, `each_check_of_several_gets_its_own_hit`.
- Clean output or an unmatched code gives no hits — `a_clean_run_has_no_hits`, `a_code_with_no_comment_has_no_hits`.
- An error outside the parser range remains a hit — `an_error_level_comment_that_is_no_parse_code_is_a_hit`.
- Files outside the folder contribute no hits — `a_comment_on_a_file_outside_the_folder_is_not_a_hit`.
- Unparsed scripts do not prevent hits from other scripts — `an_unparsed_script_does_not_fail_the_read_and_the_other_files_hits_return`.
- Exit 2 or 3 or a signal fails even with empty comments — `exit_2_with_empty_comments_is_not_an_answer`, `a_bad_option_is_not_an_answer`, `a_run_ended_by_a_signal_is_not_an_answer`.
- An unreadable rcfile invalidates findings — `an_unread_rcfile_fails_the_run_though_stdout_has_findings`.
- Invalid JSON fails quoting the output — `stdout_that_is_not_json_is_an_error`.

## read_shellcheck

- Exits 0 and 1 accept JSON comments and select exact SC codes — `a_clean_run_has_no_hits`, `only_the_checked_code_becomes_a_hit`.
- Other statuses or signals fail with the exit and output — `exit_2_with_empty_comments_is_not_an_answer`, `a_bad_option_is_not_an_answer`, `a_run_ended_by_a_signal_is_not_an_answer`.
- An `unable to read --rcfile` diagnostic fails with that line despite valid output — `an_unread_rcfile_fails_the_run_though_stdout_has_findings`.
- An invalid report fails with the start of the output — `stdout_that_is_not_json_is_an_error`.
- Outside files give no hits — `a_comment_on_a_file_outside_the_folder_is_not_a_hit`.
- Outside parse failures do not add skipped paths — `unparsed_scripts_keep_their_first_error_and_only_matching_parser_hits`.
- Each unparsed file appears once with its first error code and message in encounter order — `unparsed_scripts_keep_their_first_error_and_only_matching_parser_hits`.
- A matching parser error remains a hit; other comments on that script are dropped even when earlier or in the parser range — `unparsed_scripts_keep_their_first_error_and_only_matching_parser_hits`.
- Other scripts retain their matching hits — `unparsed_scripts_keep_their_first_error_and_only_matching_parser_hits`.

## run_shellcheck

- A listed code on an eligible script yields its finding and counts output — `shellcheck_entry_reports_sc2086_finding_and_missing_program`.
- Requested paths do not narrow the folder's script run — `shellcheck_cannot_runs_over_the_folder`.
- Listing errors and running outside a repository fail the rule — `shellcheck_failed_listing_and_outside_repository`, `shellcheck_outside_repository_without_git_fails_version_control_unavailable`.
- Missing ShellCheck gives unavailable with no output count — `shellcheck_entry_reports_sc2086_finding_and_missing_program`.
- No applicable script gives no files before checking the bundled code list for membership — `a_code_not_in_the_list_with_no_script_is_no_files_not_not_listed`.
- An eligible script with a code absent from the bundled list gives not listed — `a_well_formed_code_off_the_list_is_not_listed_and_nothing_runs`, `shellcheck_unlisted_code_uses_one_version_probe`.

## run_shellcheck_with

- Never batched; a command line past 32,767 characters fails the rule before ShellCheck runs, naming the limit — `run_shellcheck_with_refuses_an_oversized_file_list_before_launch`.
- An unreadable code list fails before listing scripts — `a_list_that_cannot_be_read_fails`.
- A listing failure stops the run unchanged — `a_failed_listing_stops_before_the_check_run`.
- No scripts or none in the rule's paths gives no files without running — `no_shell_files_is_no_files_and_nothing_runs`, `scripts_outside_the_rules_paths_are_no_files_and_nothing_runs`.
- No applicable script takes precedence over an unlisted code — `a_code_not_in_the_list_with_no_script_is_no_files_not_not_listed`.
- An unlisted code, including a leading-zero variant, stops with the code and list version and no run — `a_code_not_in_the_list_is_not_listed_and_nothing_runs`, `a_leading_zero_code_is_not_in_the_list_so_it_is_not_listed_and_nothing_runs`.
- An applicable script and listed code give one counted run over the scripts and the matching hits — `a_script_inside_the_rules_paths_reaches_the_check_run`, `the_scripts_reach_the_check_run_which_is_read_and_counted_once`.
- An explicit config becomes the rcfile — `the_rules_config_is_the_rcfile`.
- A clean script gives no hits and zero counted characters — `tracked_clean_script_has_no_hits_and_counts_output`.
- A missing program gives unavailable — `shellcheck_entry_reports_sc2086_finding_and_missing_program`.
- An unreadable answer with empty stderr fails with the exit code and parse reason — `a_check_run_that_is_not_json_is_the_parse_failure`.
- Nonempty stderr replaces the parse reason on an unreadable answer — `a_check_run_that_is_not_json_is_the_parse_failure`.
- All unparsed files are recorded as skips, including ones outside the rule's scope — `unparsed_scripts_fail_only_when_the_rule_has_no_other_script`.
- A parsed script in scope or an empty requested scope prevents an all-unparsed failure — `unparsed_scripts_fail_only_when_the_rule_has_no_other_script`.
- When every script in a nonempty scope is unparsed the run fails naming only in-scope reasons — `unparsed_scripts_fail_only_when_the_rule_has_no_other_script`.
- Multiple in-scope failures are separated by semicolons in report order — `unparsed_scripts_fail_only_when_the_rule_has_no_other_script`.

## shell_files_with

- Empty input gives no scripts — `nothing_listed_gives_none`.
- Tracked and untracked scripts retain listing order with folder-relative paths — `an_untracked_script_listed_after_the_tracked_ones_is_kept`, `paths_come_back_relative_to_the_folder`.
- Outside paths are ignored without inspection — `a_path_outside_the_folder_is_dropped_and_not_probed`.
- Vanished files and symlinks are omitted without reading symlink targets — `a_vanished_path_is_dropped`, `a_symlinked_script_is_dropped_and_its_target_kept`, `an_extensionless_symlink_is_dropped_and_its_head_never_read`.
- Only `sh`, `bash`, `ksh` and `dash` extensions qualify; other extensions are skipped without reading their heads — `only_the_shell_extensions_are_kept_and_their_heads_are_read`, `a_shell_extension_accepts_a_shell_shebang_or_no_shebang`.
- A shell extension accepts empty content, no shebang, a shebang naming no interpreter, or a supported shell — `a_shell_extension_accepts_a_shell_shebang_or_no_shebang`.
- Another interpreter excludes a shell extension through 256 bytes but not at 257 — `a_shell_extension_accepts_a_shell_shebang_or_no_shebang`.
- Extensionless files require a supported shebang of at most 256 bytes — `an_extensionless_file_with_a_shell_shebang_is_kept`, `a_shebang_of_another_shell_is_dropped`, `extensionless_shebang_without_newline_is_listed_at_256_bytes_but_not_257`.
- An unreadable head drops a file with or without a shell extension — `a_file_head_cannot_read_is_dropped`, `a_shell_extension_with_an_unreadable_head_is_dropped`.

## is_shell_extension

- Only sh, bash, ksh and dash, case-sensitive — `is_shell_extension_cases`.

## shellcheck_answered

- Each matching raw comment counts in characters, including Unicode and internal whitespace, even without a level — `shellcheck_answered_counts_records`.
- A parser error counts for a nonempty check list even without a code match — `shellcheck_answered_counts_records`.
- An empty check list counts nothing even for parser errors — `shellcheck_answered_counts_records`.
- No matches or an unreadable report gives zero — `shellcheck_answered_counts_records`.
- An unreadable comment stops counting at the previous total — `shellcheck_answered_counts_records`.

## shellcheck_cmd

- ShellCheck runs in the supplied folder without `SHELLCHECK_OPTS` regardless of config — `the_program_is_shellcheck_run_in_the_folder_given`, `shellcheck_opts_is_removed_with_or_without_a_config`.
- Without a config JSON1 and all checks are enabled with `--norc` and files after `--` — `with_no_config_no_rc_file_is_read_and_the_files_follow_the_double_dash`.
- A config stays one `--rcfile=` argument even with a leading dash — `a_config_is_one_rcfile_argument_before_the_double_dash`, `a_config_beginning_with_a_dash_stays_one_argument`.
- Dash-prefixed names follow `--`; a lone dash becomes `./-` — `a_file_beginning_with_a_dash_comes_after_the_double_dash`, `a_file_named_dash_is_passed_as_a_path_not_as_stdin`.

## shellcheck_refusal

- `SC` plus one or more ASCII digits passes, including zero and leading zeros — `one_code_is_not_refused`.
- Empty, prefix-only, lowercase, unprefixed, signed, mixed and comma-separated checks are refused — `anything_but_one_code_is_refused`.
- The refusal names the check and gives an example of one code — `the_reason_names_the_check`.

## shellcheck_version

- Exit 0 gives the trimmed text after `version:` in stdout — `the_first_version_line_is_read`.
- Leading indentation is ignored and the first version line wins even if empty — `the_first_version_line_is_read`, `an_empty_version_gives_none`.
- A missing or whitespace-only version gives none — `stdout_with_no_version_line_gives_none`, `an_empty_version_gives_none`.
- An unsuccessful probe gives no version even with a version line — `a_probe_that_did_not_exit_0_gives_none`.

## is_sql_source

- A filename ending in `.sql`, `.sql.j2`, `.dml`, `.ddl` or `.pkb` matches in any ASCII case — `is_sql_source_cases`.
- A different ending, including plain `.j2` or a backup suffix, does not match — `is_sql_source_cases`.
- A missing or non-UTF-8 filename does not match — `is_sql_source_cases`.

## no_dialect

- Stderr containing `No dialect was specified` gives instructions to set `dialect` under `[sqlfluff]` in `.sqlfluff` — `no_dialect_cases`.
- Empty or unrelated stderr gives no reason — `no_dialect_cases`.

## parse_sqlfluff

- Exit 1 with violations gives hits in report order with relative path, start line and column and `code: description` — `parse_sqlfluff_cases`.
- A named check keeps violations reported under a different code — `name_finds_spacing`.
- Exit 0 keeps warnings as hits — `parse_sqlfluff_cases`.
- A clean report gives no hits — `parse_sqlfluff_cases`.
- A narrower folder drops outside paths and shortens those inside — `parse_sqlfluff_cases`.
- A PRS or TMP violation fails the report with file, line, code and description — `parse_sqlfluff_cases`.
- LXR also fails the report, even outside the selected folder — `parse_sqlfluff_cases`.
- An exit other than 0 or 1 fails with the start of the output — `parse_sqlfluff_cases`.
- A signal fails even with valid JSON — `parse_sqlfluff_cases`.
- Missing or invalid report JSON on an accepted exit fails quoting the output — `parse_sqlfluff_cases`.

## run_sqlfluff

- Each path batch follows `--` and hits come back in batch order — `run_sqlfluff_selects_inputs_and_sets_home_before_launch`.
- A source listing error stops the rule — `run_sqlfluff_selects_inputs_and_sets_home_before_launch`.
- No applicable SQL file gives no files even when sqlfluff is absent — `no_sql_file_precedes_missing_engine`.
- A path selection restricts the checked files and findings — `sqlfluff_narrow`.
- A selection missing every applicable file gives no files under the requested paths — `run_sqlfluff_selects_inputs_and_sets_home_before_launch`.
- The repository top supplies the home directory, falling back to the rule folder if the top cannot be determined — `run_sqlfluff_selects_inputs_and_sets_home_before_launch`.
- An absent executable makes the check unavailable — `missing_engine_is_not_available`.
- Other launch errors stop the run — `run_sqlfluff_selects_inputs_and_sets_home_before_launch`.
- A code or rule name returns the matching findings — `code_finds_spacing`, `name_finds_spacing`.
- A clean file returns no hits — `clean_file`.
- Inline noqa, ignore files and excluded rules do not hide violations — `inline_noqa_does_not_suppress`, `ignore_file_does_not_suppress`, `exclude_rules_does_not_suppress`.
- A missing dialect makes the check unavailable even with a dialect above the repository — `missing_dialect_is_not_available`, `above_top_dialect_is_not_loaded`.
- An unknown reference stops as an unknown check — `unknown_check_is_not_available`.
- Each report is checked for omitted inputs against only its own batch's files — `run_sqlfluff_selects_inputs_and_sets_home_before_launch`.
- An omitted input fails with the engine's explanation — `large_file_fails`.
- An unreadable report or SQL parse error fails the rule — `dbt_templater_fails`, `ignored_parsing_error_fails`, `run_sqlfluff_selects_inputs_and_sets_home_before_launch`.

## sqlfluff_cmd

- Without a config the JSON lint command selects the check, disables suppressions and ends in `--` before each batch of filenames, including leading dashes — `sqlfluff_cmd_cases`.
- A supplied config adds `--config=<path>` before `--` — `sqlfluff_cmd_cases`.
- The command runs in the supplied folder, sets HOME and on Windows USERPROFILE to the supplied home, and clears XDG_CONFIG_HOME, PYTHONPATH and PYTHONUSERBASE — `sqlfluff_cmd_cases`.

## sqlfluff_reads

- The rule folder through the repository top and ancestors of checked files contribute setup.cfg, tox.ini, pep8.ini, .sqlfluff and pyproject.toml — `sqlfluff_reads_lists_the_configs_sqlfluff_reads`.
- Unchecked subfolders, paths above the top, the real home and .sqlfluffignore contribute nothing — `sqlfluff_reads_lists_the_configs_sqlfluff_reads`.
- A rule config does not replace discovery — `sqlfluff_reads_lists_the_configs_sqlfluff_reads`.
- The top's `.config/sqlfluff` takes precedence over the macOS fallback in `Library/Application Support/sqlfluff` — `sqlfluff_reads_lists_the_configs_sqlfluff_reads`.
- On Windows an empty primary search falls back to `LOCALAPPDATA/sqlfluff/sqlfluff` when set — `sqlfluff_reads_lists_the_configs_sqlfluff_reads`.
- On Windows the listed config path renders with one separator per part (a name joined with '/' fails): the top's `.config/sqlfluff` (sqlfluff_reads.rs:12) and the local fallback (:20); Windows only — `sqlfluff_reads_lists_the_configs_sqlfluff_reads`.
- No config gives an empty list — `sqlfluff_reads_lists_the_configs_sqlfluff_reads`.
- A config the engine would read that is there but unreadable fails the reads list — `sqlfluff_reads_lists_the_configs_sqlfluff_reads`.
- A nested .sqlfluff two or more folders below the checked folder that cannot be read names the file in its why with one separator per OS — `sqlfluff_reads_nested_unreadable_two_deep`.
- An unreadable config under a relative LOCALAPPDATA written with '/' two folders deep names the file with one separator on Windows (the project config elsewhere) — `sqlfluff_reads_localappdata_nested_unreadable`.

## sqlfluff_refusal

- One reference of ASCII letters, digits, underscores and noninitial dots passes — `sqlfluff_refusal_cases`.
- Empty and dot-led references are refused — `sqlfluff_refusal_cases`.
- Lists, spaces, dashes and glob characters are refused with the offending check — `sqlfluff_refusal_cases`.

## sqlfluff::unknown_rule

- An exact single-quoted item anywhere in the unknown-reference list returns the trimmed stderr warning — `unknown_rule_cases`.
- A different reference, prefix or case does not match — `unknown_rule_cases`.
- Empty or unrelated stderr gives no warning — `unknown_rule_cases`.

## unreported_files

- Missing inputs are named in input order with trimmed stderr, even for an empty report — `unreported_files_cases`.
- The same basename in another folder does not count as reported — `unreported_files_cases`.
- A complete report gives no reason — `unreported_files_cases`.
- Unreadable report JSON gives no missing-file diagnosis — `unreported_files_cases`.

## configs_stop

- A check enabled for every file proceeds — `configs_stop_settles_on_every_files_config`.
- A check enabled nowhere is unavailable — `configs_stop_settles_on_every_files_config`.
- An empty file list also makes the check unavailable — `configs_stop_settles_on_every_files_config`.
- Mixed settings fail naming the first disabled file regardless of order — `configs_stop_settles_on_every_files_config`.
- A probe or config error stops immediately without probing later files — `configs_stop_settles_on_every_files_config`.

## is_css_source

- A final `css` extension matches in any ASCII case — `is_css_source_cases`.
- Other or missing extensions, including SCSS and source maps, do not match — `is_css_source_cases`.

## parse_stylelint

- A report keeps only the requested rule's warnings in file order with relative path, line, column and text — `parse_stylelint_reads_the_checks_warnings_or_fails`.
- Missing positions remain absent — `parse_stylelint_reads_the_checks_warnings_or_fails`.
- A clean file or a file outside the folder contributes no hits — `parse_stylelint_reads_the_checks_warnings_or_fails`.
- Another unknown rule does not hide the requested findings — `parse_stylelint_reads_the_checks_warnings_or_fails`.
- Ignored files and CSS syntax errors fail the report — `parse_stylelint_reads_the_checks_warnings_or_fails`.
- A rewritten file, parse error entry or invalid option also fails the report at the first affected file — `parse_stylelint_reads_the_checks_warnings_or_fails`.
- No readable report fails quoting the output — `parse_stylelint_reads_the_checks_warnings_or_fails`.

## printed_config

- A non-null rule setting counts as enabled, including an empty options array — `printed_config_reads_the_check_fix_quiet_and_failures`.
- An absent or null rule is off — `printed_config_reads_the_check_fix_quiet_and_failures`.
- A failed probe preserves exit code and stderr — `printed_config_reads_the_check_fix_quiet_and_failures`.
- Exit 0 without a JSON object fails naming the file and quoting output — `printed_config_reads_the_check_fix_quiet_and_failures`.
- Enabling fix fails without an exit code because it rewrites files — `printed_config_reads_the_check_fix_quiet_and_failures`.
- Enabling quiet fails without an exit code because it hides warnings — `printed_config_reads_the_check_fix_quiet_and_failures`.
- Null, false, zero and empty strings turn these options off; nonzero numbers, nonempty strings, arrays and objects turn them on — `printed_config_reads_the_check_fix_quiet_and_failures`.

## report_line

- The last trimmed line starting with `[` wins even before trailing text — `report_line_cases`.
- A bracket only within a line gives no report — `report_line_cases`.

## report_why

- An ignored file gives an ignoreFiles error with its relative name or the original outside path — `report_why_says_why_a_result_is_no_answer`.
- An autofixed file gives a rewrite error — `report_why_says_why_a_result_is_no_answer`.
- A CssSyntaxError warning gives a parse failure with the warning text — `report_why_says_why_a_result_is_no_answer`.
- Without that warning a parseErrors entry gives the parse failure — `report_why_says_why_a_result_is_no_answer`.
- An invalid option gives a config error naming the file and option problem — `report_why_says_why_a_result_is_no_answer`.
- Ordinary findings and clean results give no reason — `report_why_says_why_a_result_is_no_answer`.

## run_stylelint

- CSS files give the rule's findings or a clean result — `stylelint_rule_reports_findings_suppressions_errors_and_absence`.
- No applicable CSS gives no files before engine availability matters — `stylelint_rule_reports_findings_suppressions_errors_and_absence`.
- Source listing errors stop the rule — `run_stylelint_stops_on_listing_error`.
- Config failures, unavailable checks and unreadable CSS reach the caller as stops — `stylelint_rule_reports_findings_suppressions_errors_and_absence`.

## run_stylelint_with

- Paths run in batches and hits come back in batch order — `run_stylelint_with_batches_in_order`.
- A failed listing stops before probes — `run_stylelint_with_probes_runs_and_settles`.
- No applicable file gives no files even without stylelint — `stylelint_rule_reports_findings_suppressions_errors_and_absence`.
- Only files under the requested paths are checked — `stylelint_narrow`.
- A selection covering no applicable file gives no files under the requested paths — `run_stylelint_with_probes_runs_and_settles`.
- A supplied rule config applies to each file's probe — `run_stylelint_with_probes_runs_and_settles`.
- Missing stylelint or a check enabled nowhere makes the rule unavailable — `stylelint_rule_reports_findings_suppressions_errors_and_absence`.
- A broken config or a check disabled for just some files fails the rule — `stylelint_rule_reports_findings_suppressions_errors_and_absence`.
- Fix, including nested fix, and quiet stop the run without rewriting sources — `stylelint_rule_reports_findings_suppressions_errors_and_absence`.
- Failure to write empty suppressions fails without an exit code — `run_stylelint_with_probes_runs_and_settles`.
- Inline disables, .stylelintignore and saved suppressions do not hide findings — `stylelint_rule_reports_findings_suppressions_errors_and_absence`.
- An unknown rule gives the engine's unknown-rule warning — `stylelint_rule_reports_findings_suppressions_errors_and_absence`.
- A failed run with a report gives the specific ignored-file or syntax diagnosis — `stylelint_rule_reports_findings_suppressions_errors_and_absence`.
- Without a more specific report error the original failure stands — `run_stylelint_with_probes_runs_and_settles`.

## stylelint_counted

- Without a report all stderr characters count — `stylelint_counted_records`.
- Text outside the trimmed report counts even with no matching warning — `stylelint_counted_records`.
- Only selected warning records add their raw character lengths, counting Unicode characters once — `stylelint_counted_records`.
- An unreadable report contributes nothing inside the report line — `stylelint_counted_records`.
- An unreadable warning stops counting at the preceding total — `stylelint_counted_records`.

## stylelint_reads

- An explicit config replaces all discovery — `stylelint_reads_lists_applicable_configs`.
- An unreadable explicit config fails the reads list with no fallback — `stylelint_reads_lists_applicable_configs`.
- An unreadable explicit config two or more folders deep names the file in its why with one separator per OS — `stylelint_reads_explicit_config_nested_unreadable`.
- Each file contributes its nearest config, with shared paths listed once in sorted order — `stylelint_reads_lists_applicable_configs`.
- A package.json with a stylelint key wins over a sibling rc file — `stylelint_reads_lists_applicable_configs`.
- A package without that key and blank configs are skipped — `stylelint_reads_lists_applicable_configs`.
- On Windows the listed config path renders with one separator per part (a name joined with '/' fails): the `.config` name (stylelint_reads.rs:66) and the global folder (:85-87); Windows only — `stylelint_reads_lists_applicable_configs`.
- Search includes HOME but not its parents, falling back to the platform global config — `stylelint_reads_lists_applicable_configs`.
- Without APPDATA on Windows or XDG_CONFIG_HOME on other non-macOS systems the global search uses the home directory when available — `stylelint_reads_lists_applicable_configs`.
- No config gives no paths — `stylelint_reads_lists_applicable_configs`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `stylelint_reads_lists_applicable_configs`.
- A nested .stylelintrc two or more folders below the checked folder that cannot be read names the file in its why with one separator per OS: '/' on macOS, '\' below the folder on Windows — `stylelint_reads_nested_unreadable_two_deep`.
- An unreadable global config under a relative APPDATA or XDG_CONFIG_HOME written with '/' two folders deep names the file with one separator per OS (Library/Preferences on macOS) — `stylelint_reads_global_nested_unreadable`.

## stylelint_refusal

- Lowercase ASCII names with digits, hyphens, slashes and an optional leading `@` pass — `stylelint_refusal_refuses_what_is_not_a_rule_name`.
- Empty names and `@` alone are refused — `stylelint_refusal_refuses_what_is_not_a_rule_name`.
- Capitals, including CssSyntaxError, embedded `@`, spaces and other punctuation are refused — `stylelint_refusal_refuses_what_is_not_a_rule_name`.

## stylelint_report

- A JSON report on stderr gives file results even after Node warnings — `stylelint_report_reads_the_last_report_line_of_stderr`.
- Empty stderr, config errors and stdout-only reports give no report — `stylelint_report_reads_the_last_report_line_of_stderr`.
- Malformed JSON on the last bracket-led line gives no report even after valid JSON — `stylelint_report_reads_the_last_report_line_of_stderr`.

## stylelint_unknown

- An exact rule match with text starting `Unknown rule ` gives the warning including suggestions — `stylelint_unknown_finds_the_checks_unknown_rule_warning`.
- A different rule or prefix gives no warning — `stylelint_unknown_finds_the_checks_unknown_rule_warning`.
- Ordinary findings or no report give no warning — `stylelint_unknown_finds_the_checks_unknown_rule_warning`.

## is_swift_manifest

- Exactly `Package.swift` matches at the root or below — `is_swift_manifest_cases`.
- Different case, a backup suffix and Package.resolved do not match — `is_swift_manifest_cases`.

## swift_version

- On exit 0 the word after `Swift version` on stdout gives the version, not the driver's version — `swift_version_cases`.
- When stdout supplies no version, a version on stderr is used — `swift_version_cases`.
- Driver output alone gives no version — `swift_version_cases`.
- A marker without a following word on either stream gives no version — `swift_version_cases`.
- An unsuccessful exit gives no version even with version text — `swift_version_cases`.

## parse_swiftlint

- Only the requested rule gives hits in output order with relative path, line, character and reason — `only_the_checked_rule_becomes_hits_in_output_order`.
- A null character leaves the column absent — `a_null_character_is_no_column`.
- A clean array gives no hits — `a_clean_run_has_no_hits`.
- A private temporary folder accepts paths with or without the leading `/private` — `private_path_tmp_folder_keeps_a_printed_tmp_finding`, `private_path_tmp_folder_keeps_a_printed_private_tmp_finding`.
- A checked path outside both forms fails naming the path and folder — `private_path_checked_violation_outside_the_folder_is_an_error`, `private_path_checked_finding_outside_both_tmp_forms_is_an_error`.
- An outside path for another rule is ignored — `private_path_outside_finding_of_another_rule_is_filtered_before_placement`.
- An invalid-identifier warning for the check fails even beside an empty array — `d1_swiftlint_invalid_identifier_warning_is_an_error`.
- Invalid JSON quotes stderr or, when empty, the first 200 bytes of stdout — `stdout_that_is_not_json_quotes_stderr`, `with_stderr_empty_the_error_quotes_the_first_200_bytes_of_stdout`.

## config_missing

- The one absent test for a config (internal): only not found, not a folder and not a file mean a config is absent; every other read error means it is there — `config_missing_cases`.

## config_there

- A file whose read fails for a reason other than nothing being there is there — `config_there_cases`.

## held_or_why

- A missing name (not found, not a folder, not a file) gives no text; any other read error, or bytes that are not UTF-8, gives the unreadable why naming the file — `held_or_why_cases`.

## held_reads

- Keeps, in order, the paths that hold text and drops the absent; the first unreadable path gives its why — `held_reads_cases`.

## held_text

- Reads a config as UTF-8 text: the text; nothing when `config_missing` says absent; or the error, a read error or `not UTF-8 text` — `held_text_cases`.

## unreadable_why

- The why for a config cctao cannot read: `<file>: cctao cannot read it: <error>; exceptions go in the rule file` — `unreadable_why_cases`.

## file_or_noted

- A discovery look that records the first failed look's `unreadable_why` and answers false; the caller refuses with it before the engine runs — `file_or_noted_cases`.

## refuse_unread

- Fails the rule with the recorded why, if there is one; the one refusal phpstan, actionlint, hadolint, yamllint and markdownlint-cli2 use — `refuse_unread_cases`.

## root_holding

- The nearest folder at or above the rule's folder, bounded by the top where given, that holds the named file. A file there sets the root; nothing there goes on to the parent; any other look error fails the rule with `unreadable_why` and never takes the parent (ADR 0132) — `root_holding_cases`.

## nested_off_why

- A `.swiftlint.yml` in any folder above a covered file and below the rule's folder whose top-level `disabled_rules` names the check, as a list item, flow item, quoted item or scalar, gives the why naming the file, the item's line and `disabled_rules` (SPEC-engines-common, No silencer is honoured unseen: SwiftLint, refused) — `nested_off_why_cases`.
- A nested `child_config` or `parent_config` that is not null gives the why naming the file, the line and the key; within one file the first such entry in document order decides — `nested_off_why_cases`.
- A nested config whose text the YAML reader rejects gives the why naming the file and the reader's line; one whose read fails other than not found, not a folder or not a file gives the why naming the file and the read error — `nested_off_why_cases`.
- The folder's own config, a nested `only_rules`, a `.swiftlint.yml` that is not a file, a config above no covered file, a covered path with a non-plain part and no config give no refusal and no entry; the first refusal by folder order decides, even after an earlier folder gave an entry — `nested_off_why_cases`.
- A nested config whose top-level `disabled_rules` names rules other than the check gives one entry: the config relative to the rule folder, and the why `disables <names>; cctao cannot tell whether one is another name SwiftLint accepts for <check>, so files under <folder> may not be checked for it`, the names in document order joined by `, ` (SPEC-report WO-report-1, uncertain) — `nested_off_why_cases`.
- Several such configs give one entry each, in folder order — `nested_off_why_cases`.
- Windows: the entry's path and folder use `/` — `windows_entry_path_and_folder_use_forward_slashes`.

## run_swiftlint

- The check run names every covered Swift file, sorted, after the pick and config arguments; other commands get no operands — `run_swiftlint_appends_only_covered_swift_files_to_the_check`.
- With no rule config, the folder's own `.swiftlint.yml` that is there but cannot be read as text fails the rule before SwiftLint runs, with or without params: `.swiftlint.yml: cctao cannot read it: <error>; exceptions go in the rule file` — `run_swiftlint_refuses_an_unreadable_own_config_before_launch`.
- A rule that covers no Swift file stops with NoFiles "no file its engine checks" before SwiftLint runs (SPEC-engines-common, SwiftLint) — `run_swiftlint_stops_before_launch_when_the_rule_covers_no_swift_file`.
- A check command past the 32,767-character limit is Failed with the command-line why before SwiftLint runs (SPEC-engines, batching) — `run_swiftlint_fails_before_launch_when_the_check_command_is_too_long`.
- A folder with no working copy stops with the listing's Failed before anything runs (SPEC-engines-common, No silencer is honoured unseen: SwiftLint) — `run_swiftlint_fails_before_launch_without_a_working_copy`.
- `excluded` and `included` in the folder's `.swiftlint.yml` hide no covered file; `--only-rule` overrides the folder's `disabled_rules` and `only_rules` and a nested `only_rules` (SPEC-engines-common, No silencer is honoured unseen: SwiftLint) — `swiftlint_config_silencers_are_turned_off`.
- With no rule config and no params, a nested `.swiftlint.yml` whose `disabled_rules` names the check fails the rule before SwiftLint runs, with the why naming the file, the line and the setting (SPEC-engines-common, No silencer is honoured unseen: SwiftLint, refused) — `swiftlint_config_silencers_are_turned_off`.
- A rule config or a threshold run passes `--config`, and SwiftLint then reads no nested config: a nested `disabled_rules` naming the check hides no finding (SPEC-engines-common, No silencer is honoured unseen: SwiftLint, turned off) — `swiftlint_config_silencers_are_turned_off`.
- With no rule config and no params, the nested entries go into the rule's uncertain list only when SwiftLint's run succeeds; a rule config or a threshold run gives none — `run_swiftlint_carries_nested_uncertainty`, `run_swiftlint_writes_no_uncertainty_when_the_run_fails`.
- Under a run's paths, a nested config's entry is kept only when a covered file at any depth under its folder lies under one of the paths; with no paths every entry is kept, and refusals still read every covered file — `run_swiftlint_carries_nested_uncertainty`.
- A repository reached through a link (a symlink, or /tmp on macOS) reports the finding at its repository-relative place — `swiftlint_finding_in_a_repository_reached_through_a_link_is_placed`.
- A threshold run keeps the repository config and checks a file under `excluded` — `swiftlint_complexity_threshold_keeps_the_repository_config_and_checks_excluded_files`.

## swiftlint_reads

- An explicit config leaves no discovered paths with or without parameters — `swiftlint_reads_cases`.
- With parameters only the rule folder's own .swiftlint.yml counts when present — `swiftlint_reads_cases`.
- Without parameters the rule folder's config and every nested config between each source and the rule folder count, never one above the folder — `swiftlint_reads_cases`.
- A .swiftlint.yml that is there but cannot be read, the rule folder's own or a nested one, fails the reads list; one that is not a file is left out — `swiftlint_reads_unreadable_cases`.
- A nested .swiftlint.yml two or more folders below the checked folder that cannot be read names the file in its why with one separator per OS: '/' on macOS, '\' below the folder on Windows — `swiftlint_reads_nested_unreadable_two_deep`.

## swiftlint_refusal

- `custom_rules` is refused in favor of the custom rule's own identifier — `custom_rules_is_refused_with_the_reason`.
- Other identifiers pass — `other_checks_are_not_refused`.

## swiftlint::unknown_rule

- The matching invalid-identifier warning returns only its trimmed line, including on CRLF input — `the_warning_amid_the_identifier_list_is_that_line`, `a_crlf_line_loses_its_carriage_return`.
- A comma list matches only as the entire quoted value — `a_list_check_is_matched_as_the_whole_quoted_value`.
- Another identifier, unrelated stderr and empty stderr give no warning — `a_warning_naming_another_id_is_none`, `stderr_without_the_warning_is_none`, `empty_stderr_is_none`.

## hits_tessera

- Every rule is unavailable for lack of an adapter without looking up or running a program — `a_tessera_rule_is_not_available_and_touches_no_program`.

## vale::config_stop

- A named style with configs inside the repository proceeds — `config_stop_cases`.
- An outside config takes precedence over style selection and makes the check unavailable, including a sibling prefix or escaping `..` — `config_stop_cases`.
- An unrooted config is treated as outside — `config_stop_cases`.
- On Windows a plain path is judged against a verbatim repository top — `config_stop_windows_cases`.
- A missing style or prefix-only match makes the check unavailable naming the root config and style — `config_stop_cases`.
- With no file to name the missing-style reason refers to the repository's Vale config — `config_stop_cases`.

## is_vale_source

- Supported lowercase markup and text extensions select prose files — `is_vale_source_cases`.
- Supported lowercase code extensions select files for comment checking — `is_vale_source_cases`.
- Other cases, unsupported formats and names without an extension, including `.md` alone, do not match — `is_vale_source_cases`.
- A non-UTF-8 extension does not match — `is_vale_source_cases`.

## parse_vale

- Exact check matches give hits in path then alert order with line, span start and message — `parse_vale_cases`.
- Other checks, prefixes and clean reports give no matching hits — `parse_vale_cases`.
- Paths inside the folder become relative and outside paths are dropped — `parse_vale_cases`.
- W101 alone does not hide findings — `parse_vale_cases`.
- An error object fails with code and text even beside findings — `parse_vale_cases`.
- Invalid stdout fails quoting the output — `parse_vale_cases`.

## ValeConfig::read

- Global styles precede section styles in glob order, keeping each style once — `vale_config_read_cases`.
- Section styles alone suffice and unset vocabulary gives an empty list — `vale_config_read_cases`.
- The resolved vocabulary, paths and root config are retained — `vale_config_read_cases`.
- An empty root is omitted and additional config files follow in first-occurrence order — `vale_config_read_cases`.
- `no config file found` on stderr makes the check unavailable naming the accepted config names — `vale_config_read_cases`.
- The same phrase on stdout also makes the check unavailable before JSON decoding — `vale_config_read_cases`.
- An unreadable config result fails with the exit code and trimmed stderr, falling back to stdout for blank stderr — `vale_config_read_cases`.

## vale_errors

- Error objects starting with a lone opening brace return Code and Text in order even after W101 — `vale_errors_cases`.
- Human text and empty stderr give no errors — `vale_errors_cases`.
- A malformed object is skipped without losing later valid objects — `vale_errors_cases`.

## vale_filter

- One filter argument selects the exact rule and includes a failing integer conversion when no loaded rule matches — `vale_filter_cases`.

## vale_reads

- A named config replaces discovery — `vale_reads_lists_the_config_vale_finds_or_the_rule_config`.
- An unreadable named config fails the reads list with no fallback — `vale_reads_lists_the_config_vale_finds_or_the_rule_config`.
- The nearest config wins even above the repository top — `vale_reads_lists_the_config_vale_finds_or_the_rule_config`.
- Within a folder the preference is `.vale`, `_vale`, `vale.ini`, `.vale.ini`, `_vale.ini` — `vale_reads_lists_the_config_vale_finds_or_the_rule_config`.
- No config gives no paths — `vale_reads_lists_the_config_vale_finds_or_the_rule_config`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `vale_reads_lists_the_config_vale_finds_or_the_rule_config`.
- An unreadable explicit config two or more folders deep names the file in its why with one separator per OS — `vale_reads_explicit_config_nested_unreadable`.

## vale_refusal

- `Style.Rule` with ASCII letters, digits, underscores or hyphens in each part passes — `vale_refusal_cases`.
- A missing or extra dot or an empty part is refused — `vale_refusal_cases`.
- Whitespace, quotes, slashes and non-ASCII letters are refused — `vale_refusal_cases`.

## vale_unknown

- A stderr error starting `invalid operation: int(unknown)` and quoting the exact check in the name comparison gives its trimmed text — `vale_unknown_cases`.
- Another rule, a prefix or another error does not match — `vale_unknown_cases`.
- Findings alone or an error on stdout only give no unknown check — `vale_unknown_cases`.

## vale_wrapper

- The wrapper enables suggestions and applies just the requested style to every file — `vale_wrapper_cases`.
- Only the first styles path is emitted, with no setting when absent — `vale_wrapper_cases`.
- Vocabulary names are comma-separated in order and an empty list is omitted — `vale_wrapper_cases`.
- A newline or carriage return in a written path, vocabulary or style fails naming the value — `vale_wrapper_cases`.
- A non-UTF-8 styles path fails naming the path — `vale_wrapper_refuses_a_styles_path_not_utf8`.

## code_of

- Unused attribute, class, function, import, method, property and variable prefixes map respectively to V101 through V107 — `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- Unreachable code after a statement, an unsatisfiable if and an unreachable else block map to V201 — `code_of_cases`, `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- Redundant if conditions, impossible ternary or while conditions and unreachable else expressions also map to V201 — `code_of_cases`.
- An unknown prefix gives no code — `code_of_cases`.

## exclude_arg

- An empty list gives no argument — `exclude_arg_encodes_paths_or_reports_unrepresentable_input`.
- One comma-separated argument keeps path order, appending `/*` to folders and bracketing the last file character — `exclude_arg_encodes_paths_or_reports_unrepresentable_input`.
- A multibyte final character is bracketed whole — `exclude_arg_encodes_paths_or_reports_unrepresentable_input`.
- Literal `[`, `*` and `?` are escaped as single-character classes — `exclude_arg_encodes_paths_or_reports_unrepresentable_input`.
- Windows verbatim drive paths become plain drive paths — `exclude_arg_encodes_paths_or_reports_unrepresentable_input`.
- A comma fails naming the path — `exclude_arg_encodes_paths_or_reports_unrepresentable_input`.
- Non-Unicode paths retain their bytes on Unix and fail off Unix — `exclude_arg_of_a_path_not_unicode`.

## finding_of

- A path may contain colons before the decimal line number; the result strips the confidence suffix — `finding_of_cases`.
- Missing or nondigit confidence gives no finding — `finding_of_cases`, `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- An empty confidence value gives no finding — `finding_of_cases`.
- Without a valid unsigned 32-bit line followed by colon and space there is no finding — `finding_of_cases`.

## ignored_entries

- Slash-terminated folders and `.py` files become full paths with folder flags in listing order — `ignored_entries_filters_and_preserves_listing_order`.
- The checked folder itself and paths outside it are omitted — `ignored_entries_filters_and_preserves_listing_order`.
- Empty entries, replacement characters and other file suffixes are skipped — `ignored_entries_filters_and_preserves_listing_order`.
- An empty listing gives no exclusions — `ignored_entries_filters_and_preserves_listing_order`.

## is_vulture_file

- Exactly the lowercase `py` extension matches — `is_vulture_file_cases`.
- Stubs, notebooks and uppercase extensions do not match — `is_vulture_file_cases`.
- A name without an extension does not match — `is_vulture_file_cases`.

## parse_vulture

- Exit 3 gives only the requested kind in output order with relative path, line, no column and message without confidence — `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- Outside files are omitted and paths from a parent working directory become folder-relative — `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- Exit 0 with empty output gives no hits — `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- Empty lines between findings are skipped — `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- Exit codes other than 0 and 3 fail — `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- A signal fails with a signal diagnosis — `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- Any stderr fails even beside findings — `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- A malformed line fails the report — `parse_vulture_selects_kinds_and_rejects_invalid_output`.
- An unrecognized message kind fails rather than being filtered out — `parse_vulture_selects_kinds_and_rejects_invalid_output`.

## run_vulture

- A scan excludes ignored Python trees but reports a tracked broken file as a failure — `vulture_rule_reports_findings_clean_config_warnings_and_absence`.
- Missing git or a broken index prevents a clean result — `vulture_rule_reports_findings_clean_config_warnings_and_absence`.
- The scan returns findings or a clean result and reports absent vulture as unavailable — `vulture_rule_reports_findings_clean_config_warnings_and_absence`.

## run_vulture_with

- Vulture checks the whole program in one run, never in batches — `run_vulture_with_adds_exclusions_or_stops_before_running`.
- A command line over 32,767 characters fails the rule before Vulture runs and names the limit — `run_vulture_with_adds_exclusions_or_stops_before_running`.
- An ignored-path lookup failure stops the scan — `vulture_rule_reports_findings_clean_config_warnings_and_absence`.
- No ignored paths leaves the arguments unchanged — `run_vulture_with_adds_exclusions_or_stops_before_running`.
- Representable exclusions precede the final operand and Python warnings are silenced — `run_vulture_with_adds_exclusions_or_stops_before_running`.
- An unrepresentable path fails before launch without an exit code — `run_vulture_with_adds_exclusions_or_stops_before_running`.
- A successful scan returns the selected findings — `run_vulture_with_adds_exclusions_or_stops_before_running`.
- A broken source fails and a missing executable gives unavailable — `vulture_rule_reports_findings_clean_config_warnings_and_absence`.

## vulture_answered

- Selected kinds count the original characters including newlines and Unicode — `vulture_answered_records`.
- Other kinds contribute nothing — `vulture_answered_records`.
- Empty lines are skipped without ending the count — `vulture_answered_records`.
- A malformed line stops at the preceding count — `vulture_answered_records`.
- A well-formed finding of unknown kind also stops the count — `vulture_answered_records`.

## vulture_refusal

- Exactly V101 through V107 and V201 pass — `vulture_refusal_accepts_only_supported_codes`.
- F401 is refused with V104 as the replacement — `vulture_refusal_accepts_only_supported_codes`.
- F841 is refused with V107 as the replacement — `vulture_refusal_accepts_only_supported_codes`.
- Unknown, lowercase, empty and multiple codes are refused with the supported list — `vulture_refusal_accepts_only_supported_codes`.

## config_data

- No base extends `default` and a supplied base extends the quoted path — `config_data_cases`.
- The config clears global ignore and the rule's ignore-from-file and quotes the check even for `yes` — `config_data_cases`.
- Spaces and ordinary Unicode survive while quotes and backslashes are escaped — `config_data_cases`.
- Controls below U+0020 and U+007F through U+009F use two-digit hex escapes — `config_data_cases`.
- A non-UTF-8 base fails naming the path — `config_data_refuses_a_path_not_utf8`.

## is_yaml_source

- Lowercase `.yaml` and `.yml` endings count even as the entire name — `is_yaml_source_cases`.
- Exactly `.yamllint` counts but not as a suffix of another name — `is_yaml_source_cases`.
- Other suffixes, uppercase and extensionless ordinary names do not match — `is_yaml_source_cases`.
- A non-UTF-8 filename still matches by its ending bytes — `is_yaml_source_cases`.
- A path with no filename does not match — `is_yaml_source_cases`.

## yamllint::line_of

- A warning yields path, decimal line and column, message and final rule, preserving path colons and message parentheses — `line_of_cases`.
- Error-level findings have the same fields — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.
- Other levels give no finding — `line_of_cases`.
- A missing parenthesized rule gives no finding — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.
- An empty rule or characters outside lowercase ASCII letters, digits and hyphens give no finding — `line_of_cases`.
- Missing or invalid coordinates or separators give no finding — `line_of_cases`.

## no_such_rule

- An exact `invalid config: no such rule:` line quoting the requested id is returned even after other lines — `no_such_rule_cases`.
- A different id or prefix does not match — `no_such_rule_cases`.
- Other diagnostics and empty stderr give no match — `no_such_rule_cases`.

## number

- Initial decimal digits followed immediately by a colon give the number and remaining text — `number_cases`.
- A nondigit before the colon fails — `number_cases`.
- Input without digits fails — `number_cases`.
- A missing colon immediately after the digits fails — `number_cases`.
- Zero and 4,294,967,295 are accepted — `number_cases`.
- 4,294,967,296 exceeds the range and fails — `number_cases`.

## parse_yamllint

- Exit 1 keeps selected errors and warnings in order with relative path, line, column and message alone — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.
- Exit 0 keeps warnings and gives no hits for clean output — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.
- Other checks and outside paths are omitted — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.
- Empty lines between findings are skipped — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.
- Any other exit fails naming the code — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.
- A signal fails naming the signal termination — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.
- Stderr fails even with valid findings — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.
- A syntax finding fails naming file and line regardless of the requested rule — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.
- A malformed line fails quoting the line — `parse_yamllint_selects_the_check_and_rejects_invalid_output`.

## yamllint_answered

- Selected records count original characters including CRLF and Unicode — `yamllint_answered_records`.
- Other rules add nothing — `yamllint_answered_records`.
- Empty lines are skipped without ending the count — `yamllint_answered_records`.
- A malformed line stops at the preceding total — `yamllint_answered_records`.

## yamllint_config

- An explicit path wins even when absent and is resolved from the rule folder — `yamllint_config_cases`.
- The nearest folder wins through the repository top inclusive — `yamllint_config_cases`.
- Within a folder `.yamllint` precedes `.yamllint.yaml` then `.yamllint.yml` — `yamllint_config_cases`.
- No matching file, a different name or only a config above the top gives no base — `yamllint_config_cases`.

## yamllint_reads

- A readable explicit config is the sole path — `yamllint_reads_lists_the_base_config`.
- A missing explicit config blocks discovery and gives no paths — `yamllint_reads_lists_the_base_config`.
- Otherwise the nearest recognized config through the repository top is listed — `yamllint_reads_lists_the_base_config`.
- A user config, a config above the top or no config gives no paths — `yamllint_reads_lists_the_base_config`.
- A config the engine would read that is there but unreadable fails the reads list; a search stops at it — `yamllint_reads_lists_the_base_config`.
- An unreadable explicit config two or more folders deep names the file in its why with one separator per OS — `yamllint_reads_explicit_config_nested_unreadable`.

## yamllint_refusal

- A lowercase ASCII letter followed by lowercase letters, digits or hyphens passes even for `yes` — `yamllint_refusal_cases`.
- Empty ids, initial capitals and leading hyphens are refused — `yamllint_refusal_cases`.
- A leading digit is refused — `yamllint_refusal_cases`.
- Underscores, lists, whitespace, colons, quotes and backslashes are refused — `yamllint_refusal_cases`.
