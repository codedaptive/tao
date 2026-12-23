# report: conditions

Each public function, one line per condition, with the test that checks it.

## change_rule_ids(rules)
- an ast-grep rule with count = setup-vs-tests is listed; another count, no count, another engine, or the git engine is not: base/change_rule_ids_tests.rs::only_ast_grep_setup_vs_tests_count_rules_are_change_rules
- an empty rule file gives an empty list: same test, row "empty"
- a non-string count is not count mode: same test, row "numeric"
- not-applicable rules are listed too, all in rule-file order by position: same test, row "merged order"

## keep_caused(head, base, rules, top, base_commit, folder, ports)
- a head finding whose key the base lacks is new; a base finding on a line moved by an insertion is not; LF, CRLF and CRLF-base/LF-head line text compare equal: tests/compare.rs::compares_base_commit_and_working_tree_lines
- key, count, added-lines-first and change-rule rules (count-mode and git findings kept as they come): base/pick_caused_tests.rs::compares_findings_and_keeps_change_rules
- a rename whose old path is gone (Files::read_no_follow answers NotFound) keys the base finding by the new path: tests/compare.rs::new_report_compared_renames, row old_path_gone
- a rename or copy whose old path is still there keeps the base finding's own path: same test, row old_path_restored
- a rename whose old path is a link, dangling included, or any read error but NotFound, is left out and its findings count as new: tests/no_follow.rs::keep_caused_does_not_follow_links, row "dangling link at a rename's old path"
- a head file is read through Files::read_no_follow at the repository top; a symlinked file, or one that cannot be read, gives empty line text: tests/no_follow.rs::keep_caused_does_not_follow_links, row "symlinked file reads empty"
- a base file is read through Repo::read_no_follow_at_revision at the repository top; a link, a folder, a nested repository, a path under a link or nothing there gives empty text, so a finding in a link unchanged since the base is not new; neither side follows a link at any part of the path below the top (SPEC-report, A finding's key): base/keep_caused_tests.rs::keep_caused_reads_base_without_following_links, row "link at the base reads empty"; tests/no_follow.rs::keep_caused_does_not_follow_links, row "link committed at the base and unchanged"
- on Windows a plain file keeps its line text, and a file under a junction reads as empty text at head (rule 18, run on gammaAI): tests/no_follow_windows.rs::keep_caused_reads_windows_files_without_following_junctions, rows "plain file keeps its line text" and "file under a junction reads empty"
- a line past a file's end gives empty text: base/line_text_tests.rs::extracts_line_text
- a failed Repo question is ReportError::Vcs: tests/compare.rs::new_report_compared_errors, row missing_commit
- a failed changes or added_lines question: see added_since(...)
- a rename with a path outside folder is left out: tests/compare.rs::rename_out_of_rule_folder_does_not_match_an_unrelated_file_inside

## build_report_compared_checked(rules, outcomes, base, base_findings, no_files, check, ports)
- base_mode is Compare and only caused findings are kept: tests/compare.rs::compares_base_commit_and_working_tree_lines
- approvals and unverified come from check: tests/compare.rs::compared_report_carries_the_given_approval_check
- a folder outside the repository is ReportError::Folder; a base naming no commit is ReportError::Vcs: tests/compare.rs::new_report_compared_errors
- exceptions, ordering, counts, expired, record and watch rules: as for build_report_with_no_files_checked (assemble_report_checked_tests.rs)

## build_report_with_no_files_checked(rules, outcomes, base, no_files, check, ports)
- no base: every finding kept, base_mode None, neither repo nor files asked: tests/no_base.rs::no_base_keeps_every_finding_without_touching_the_folder
- date is the UTC day of clock.wall_secs() as YYYY-MM-DD: tests/no_base.rs::no_base_report_has_a_parseable_date
- approvals and unverified come from check: tests/no_base.rs::no_base_carries_the_given_approval_check
- a flagged own rule covers nothing; a flagged tm- rule or one with NO_FILE_UNDER_PATHS_WHY is not applicable: tests/no_base.rs::a_flagged_rule_is_listed_by_whose_it_is
- with a base, a flagged own rule covers nothing and its finding is dropped: tests/new_only.rs::a_flagged_own_rule_with_a_base_covers_nothing_and_its_finding_is_dropped
- with a base: base_mode AddedLines; added lines, untracked files whole and nested repositories kept: tests/new_only.rs::new_lines_untracked_files_and_nested_repositories_are_kept
- a no-line finding is kept on a staged added file (empty included), dropped on a file that only lost lines: tests/new_only.rs::no_line_findings_include_staged_added_files_but_not_removed_lines
- a subfolder repository argument covers the whole working copy: tests/new_only.rs::subfolder_repository_argument_filters_the_whole_working_copy
- a subfolder rule folder re-roots paths for filtering and keeps them as given: tests/new_only.rs::subfolder_findings_are_rerooted_for_filtering_but_keep_their_paths
- the base filter runs before exceptions: tests/new_only.rs::base_filter_precedes_exception_matching
- a folder outside the repository, or one Files::resolve_dir refuses, is ReportError::Folder with the FileError's text; a base naming no commit is ReportError::Vcs: tests/new_only.rs::new_report_with_base_errors
- a failed changes or added_lines question: see added_since(...)
- findings sorted by path, line, col, rule; no line before line 1: build/assemble_report_checked_tests.rs::findings_come_out_sorted_by_path_line_col_rule, ::a_finding_with_no_line_sorts_before_line_one_of_its_path
- same input gives equal reports: ::the_same_input_gives_equal_reports
- counts by severity and kind: ::counts_are_by_severity_and_kind
- checked approvals decide silencing: ::checked_approvals_control_silencing_and_are_reported
- an exception holds through its expires day and is expired the day after; none never expires: ::an_exception_holds_through_its_expires_day_and_is_expired_the_day_after, ::an_exception_with_no_expires_is_never_expired_and_always_in_force
- silenced_by_rule in rule-file order, adding up to the silenced count: ::silenced_findings_are_counted_by_rule_in_rule_file_order, ::the_counts_by_rule_add_up_to_the_silenced_count
- not-available and failed sorted with a twenty-line tail: ::not_available_and_failed_are_carried_sorted_with_a_twenty_line_tail
- record states and added-line-only findings with a base: ::record_carries_outcome_and_out_of_play_states, ::record_with_base_contains_only_added_line_findings
- watch outcomes reach only the record; their exceptions stay counted: the watch_outcome rows, ::watch_exceptions_stay_counted, ::watch_record_with_base_keeps_only_added_lines

## added_since(repo, top, base)
- a failed changes question with a base is ReportError::Vcs with the RepoError: base/added_since_tests.rs::added_since, row "changes fails alone"
- a failed added_lines question is ReportError::Vcs with the RepoError: same test, row "added_lines fails"

## ReportDay::at(wall_secs)
- the YYYY-MM-DD text at the epoch: build/report_day_at_tests.rs; the day holding the second: exceptions/utc_date_tests.rs

## ReportError (Display, source)
- Vcs is "git: " and the RepoError's full Display text (not a working copy; a failure's message, signal text included; version control unavailable): error/report_error_display_tests.rs::vcs_is_prefixed_with_git
- Folder names the folder and why: error/report_error_display_tests.rs::folder_names_the_folder_and_why
- Vcs has the RepoError as source; Folder has none: error/report_error_source_tests.rs

## out_of_play(rules, no_base, no_files)
- a set-aside rule is not applicable with its reason ("no reason given" when None) and is not dropped: build/out_of_play_tests.rs::a_set_aside_rule_is_not_applicable_with_its_reason_and_not_dropped, ::a_set_aside_rule_with_no_reason_is_not_applicable_with_no_reason_given
- an only_with_base rule is listed and dropped with no base and nowhere with one, flagged or set aside included: ::a_base_only_rule_is_listed_and_dropped_with_no_base_and_nowhere_with_one
- a flagged baseline rule is not applicable with the flag's why and dropped: ::a_flagged_baseline_rule_is_not_applicable_with_the_flag_why_and_dropped and the flagged_rule_cases rows
- an unflagged rule, or an empty file, is in no list: ::an_unflagged_rule_is_in_no_list
- a flagged id naming no rule is ignored: ::a_flagged_id_naming_no_rule_is_ignored
- the first flag for an id gives the why; a watch rule is listed like any other: ::the_first_flag_for_an_id_gives_the_why
- mixed input in rule-file order, set-aside rules never dropped: ::a_mix_is_listed_in_rule_file_order_with_set_aside_rules_never_dropped

## render_text(report)
- an empty report is only the zero counts line: build/render_text_tests.rs::an_empty_report_is_only_the_zero_counts_line
- a finding's block with and without col, owner and line: ::a_finding_with_col_and_owner_shows_both, ::a_finding_with_no_line_prints_its_path_alone
- after `fix:`, `use: <library>; see <sample>`, `use: <library>`, `see: <sample>`, or nothing (the block unchanged): ::finding_library_and_sample_references_render_in_each_combination
- findings in report order; silenced not listed: ::findings_keep_report_order, ::a_silenced_finding_is_not_listed
- not-available and failed lines (code / no code), not-available first: ::a_not_available_rule_gets_its_line, ::a_failed_rule_with_a_code_shows_the_exit_code_and_no_stderr, ::a_failed_rule_without_a_code_says_no_exit_code, ::not_available_lines_come_before_failed_lines
- each engine's rule-file name: ::each_engine_has_its_rule_file_name
- the engines line: report order, not sorted, version unknown, untested, after failed and before counts: ::the_engines_line_lists_each_engine_and_version_in_report_order, ::the_engines_line_is_not_sorted, ::an_engine_without_a_version_says_version_unknown, ::an_untested_engine_says_untested_after_its_version_text, ::the_engines_line_comes_after_failed_lines_and_before_counts
- not applicable is only counted: ::a_not_applicable_rule_is_only_counted
- skipped, covers-nothing, expired and unverified lines in their places: ::skipped_lines_follow_failures_and_precede_coverage_without_changing_the_summary, ::a_covers_nothing_rule_gets_its_line, ::covers_nothing_lines_keep_report_order, ::covers_nothing_lines_come_after_failed_lines_and_before_the_engines_line, ::an_expired_exception_gets_its_line, ::expired_lines_come_after_covers_nothing_lines_and_before_the_engines_line, ::unverified_lines_follow_expired_and_precede_engines
- each count in its place; settings silencers counted: ::the_counts_line_carries_each_count_in_its_place, ::settings_silencers_are_counted_in_the_summary
- the four nouns agree with 0, 1 and 2: ::counts_line_nouns_agree_with_each_count

## utc_date(secs)
- the tuple utc_day gives becomes that Date, at a leap day, year ends and the clamp: exceptions/utc_date_tests.rs::utc_date_gives_the_utc_day_holding_the_second (calendar boundaries: utc_day_tests.rs)

## Oid::parse(text)
- 40 and 64 hex digits are ids; every other length 0..=80 is refused: oids/oid_parse_tests.rs::forty_hex_digits_is_an_id, ::sixty_four_hex_digits_is_an_id, ::thirty_nine_digits_is_not_an_id, ::forty_one_digits_is_not_an_id, ::sixty_three_and_sixty_five_digits_are_not_ids, ::every_length_but_forty_and_sixty_four_is_refused
- uppercase accepted and stored lowercase; mixed case equals lowercase: ::uppercase_is_accepted_and_stored_lowercase, ::mixed_case_equals_lowercase
- a non-hex digit (40 or 64 long), surrounding whitespace, or non-ASCII is refused: ::a_non_hex_digit_is_refused, ::surrounding_whitespace_is_not_trimmed, ::non_ascii_of_forty_bytes_is_refused
- equal ids in either case are one set member; ids order by text: oids/oid_tests.rs::the_same_id_in_either_case_is_one_set_member, ::ids_order_by_their_text

## Oid::as_str / Display
- the lowercase text, 40 and 64 long: oids/oid_as_str_tests.rs::as_str_is_the_lowercase_text, oids/oid_display_tests.rs::display_writes_the_lowercase_text

## Report::with_settings_silenced(rules, entries)
- empty, mixed, cleared, the same rule twice, repeated and replaced lists; watch kept out of report counts: build/report_with_settings_silenced_tests.rs::with_settings_silenced_replaces_contributions_and_keeps_watch_out_of_report_counts
- known rules then unknown in id order; stale contributions taken back: ::with_settings_silenced_orders_known_then_unknown_rule_counts

## Report::with_skipped(entries)
- replaces only the list, in order, and its count: build/report_with_skipped_tests.rs::with_skipped_replaces_only_the_ordered_list_and_its_count

## EngineVersion::new / with_tested
- both fields stored as given, tested true: types/engine_version_new_tests.rs::both_fields_are_stored_as_given_and_tested_is_true
- tested set as given, the rest kept, and set back: types/engine_version_with_tested_tests.rs::tested_is_set_as_given_and_the_rest_is_kept
