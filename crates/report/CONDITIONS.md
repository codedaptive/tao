# report: conditions

Each public function, one line per condition, with the test that checks it.

## change_rule_ids(rules)
- an ast-grep rule with count = setup-vs-tests is listed; another count, no count, another engine, or the git engine is not: base/change_rule_ids_tests.rs::only_ast_grep_setup_vs_tests_count_rules_are_change_rules
- an empty rule file gives an empty list: same test, row "empty"
- a non-string count is not count mode: same test, row "merged order" (its rule "numeric", count 1, is not listed)
- not-applicable rules are listed too, all in rule-file order by position: same test, row "merged order"

## keep_caused(head, base, rules, top, base_commit, folder, ports)
- a head finding whose key the base lacks is new; a base finding on a line moved by an insertion is not; LF, CRLF and CRLF-base/LF-head line text compare equal: tests/compare.rs::compares_base_commit_and_working_tree_lines
- key, count, added-lines-first and change-rule rules (count-mode and git findings kept as they come): see pick_caused(...)
- a rename whose old path is gone (Files::read_no_follow answers NotFound) keys the base finding by the new path: tests/compare.rs::new_report_compared_renames, row old_path_gone
- a rename or copy whose old path is still there keeps the base finding's own path: same test, row old_path_restored
- a rename whose old path is a link, dangling included, lies under a linked folder, or gives any read error but NotFound, is left out and its findings count as new: tests/no_follow.rs::keep_caused_does_not_follow_links, row "dangling link at a rename's old path"; tests/no_follow.rs::keep_caused_does_not_follow_linked_folders_or_read_base_entry_kinds, row "linked-folder-rename"
- a head file is read through Files::read_no_follow at the repository top; a symlinked file, a file under a linked folder, or one that cannot be read, gives empty line text: tests/no_follow.rs::keep_caused_does_not_follow_links, row "symlinked file reads empty"; tests/no_follow.rs::keep_caused_does_not_follow_linked_folders_or_read_base_entry_kinds, row "linked-folder-head"; base/keep_caused_tests.rs::keep_caused_reads_an_unreadable_head_file_as_empty (an unchanged path, so the base text is the same empty text and nothing is new)
- a base file a key needs is read at the base only when Repo::changes from the base lists its path or a folder above it, or names it as a rename's old path, or when the head's Files::read_no_follow gives FileError::Link (a link at the file or on the way, a Windows junction included), whatever changes says; any other path is unchanged by git's account and takes the head's working-tree text from the same Files::read_no_follow, content filters included, with no base read, and any other head read failure gives empty text on both sides (SPEC-report ADR 0148): base/keep_caused_tests.rs::keep_caused_reads_the_base_only_for_changed_paths, rows "linked folder on the way", "linked file" and "missing head file" among them; tests/no_follow_windows.rs::keep_caused_reads_windows_files_without_following_junctions, row "file under a junction reads empty"; base/keep_caused_tests.rs::keep_caused_report_is_unchanged_for_mixed_changed_and_unchanged_paths; tests/compare.rs::an_unchanged_ident_file_gives_no_new_finding
- a base file whose path changes names is read through Repo::read_no_follow_at_revision at the repository top; a link, a folder, a nested repository, a path under a link or nothing there gives empty text, so a finding in a link unchanged since the base is not new; neither side follows a link at any part of the path below the top (SPEC-report, A finding's key): base/keep_caused_tests.rs::keep_caused_reads_base_without_following_links, row "link at the base reads empty"; tests/no_follow.rs::keep_caused_does_not_follow_links, row "link committed at the base and unchanged"; tests/no_follow.rs::keep_caused_does_not_follow_linked_folders_or_read_base_entry_kinds, rows "linked-folder-base", "base-folder", "base-gitlink"
- a base file is read only for a base finding with a line that is not a change finding (engine git or a change rule id) and whose rule and path, taken through the renames, match a head finding's that is not a change finding, and whose path changes names; the read is at the base finding's own path, each such file once; every other base finding has empty text and nothing is read: base/keep_caused_tests.rs::keep_caused_reads_only_base_files_a_head_finding_can_meet, base/keep_caused_tests.rs::keep_caused_reads_the_base_only_for_changed_paths
- on Windows a plain file keeps its line text, and a file under a junction reads as empty text at head (rule 18, run on gammaAI): tests/no_follow_windows.rs::keep_caused_reads_windows_files_without_following_junctions, rows "plain file keeps its line text" and "file under a junction reads empty"
- a finding whose path goes outside the repository top (`../x`, `/etc/x`) has empty line text on both sides and the report does not fail: the head read answers Outside, so a file outside the top holding the line is not read; changes never names such a path, so the base takes the head's empty text and nothing is read at the base: base/keep_caused_tests.rs::keep_caused_reads_a_finding_path_outside_the_top_as_empty
- a base finding whose path from the top is not UTF-8 is never named by changes, so it takes the head's working-tree text, and the Repo is not asked for it (Unix only): base/keep_caused_tests.rs::keep_caused_does_not_ask_the_repo_for_a_base_path_that_is_not_utf8
- a line past a file's end gives empty text: see line_text(...)
- a failed Repo question is ReportError::Vcs: tests/compare.rs::new_report_compared_errors, row missing_commit
- a failed read of a needed base file (Repo::read_no_follow_at_revision) is ReportError::Vcs with that RepoError: base/keep_caused_tests.rs::keep_caused_failed_base_read_is_vcs
- a failed read of a file no head finding can meet does not stop the report: base/keep_caused_tests.rs::keep_caused_skips_a_failed_base_read_no_head_finding_can_meet
- a failed changes or added_lines question: see added_since(...)
- a rename with a path outside folder is left out: tests/compare.rs::rename_out_of_rule_folder_does_not_match_an_unrelated_file_inside

## build_report_compared_checked(rules, outcomes, base, base_findings, no_files, check, ports)
- base_mode is Compare and only caused findings are kept: tests/compare.rs::compares_base_commit_and_working_tree_lines
- approvals and unverified come from check: tests/compare.rs::compared_report_carries_the_given_approval_check
- a folder outside the repository is ReportError::Folder; a base naming no commit is ReportError::Vcs: tests/compare.rs::new_report_compared_errors
- exceptions, ordering, counts, expired, record and watch rules: see assemble_report_checked(...); rule-file ordering of the out-of-play lists: build/out_of_play_tests.rs::a_mix_is_listed_in_rule_file_order_with_set_aside_rules_never_dropped

## build_report_with_no_files_checked(rules, outcomes, base, no_files, check, ports)
- no base: every finding kept, base_mode None, neither repo nor files asked: tests/no_base.rs::no_base_keeps_every_finding_without_touching_the_folder
- date is the UTC day of clock.wall_secs() as YYYY-MM-DD: tests/no_base.rs::no_base_report_has_a_parseable_date
- approvals and unverified come from check: tests/no_base.rs::no_base_carries_the_given_approval_check
- the flagged rules come from no_files: tests/no_base.rs::no_files_flags_are_passed_through (a tm- row); whose it is (own covers nothing; tm- or NO_FILE_UNDER_PATHS_WHY not applicable): see out_of_play(...)
- with a base, a flagged own rule covers nothing and its finding is dropped: tests/new_only.rs::a_flagged_own_rule_with_a_base_covers_nothing_and_its_finding_is_dropped
- with a base: base_mode AddedLines; added lines, untracked files whole and nested repositories kept: tests/new_only.rs::new_lines_untracked_files_and_nested_repositories_are_kept
- a no-line finding is kept on a staged added file (empty included), dropped on a file that only lost lines: tests/new_only.rs::no_line_findings_include_staged_added_files_but_not_removed_lines
- a subfolder repository argument covers the whole working copy: tests/new_only.rs::subfolder_repository_argument_filters_the_whole_working_copy
- a subfolder rule folder re-roots paths for filtering and keeps them as given: tests/new_only.rs::subfolder_findings_are_rerooted_for_filtering_but_keep_their_paths
- the base filter runs before exceptions: tests/new_only.rs::base_filter_precedes_exception_matching
- a folder outside the repository is ReportError::Folder; a base naming no commit is ReportError::Vcs: tests/new_only.rs::new_report_with_base_errors; the why text of each refusal, and a failed Repo::top: see top_and_folder(...)
- with a base, a failed untracked_entries is ReportError::Vcs with that RepoError: build/build_report_with_no_files_checked_tests.rs::a_failed_untracked_listing_is_vcs
- in the added-lines mode a changed file with no added lines and a finding gives one uncertain entry and counts 1; the finding is dropped; a watch rule's and an out-of-play rule's findings there give none: ::changed_finding_without_added_lines_is_listed_as_uncertain; which files and rules: see uncertain_without_added(...)
- a failed changes or added_lines question: see added_since(...)
- exceptions, ordering, counts, expired, record and watch rules: see assemble_report_checked(...)

## assemble_report_checked(rules, outcomes, base, today, no_files, keep_new, check)
- findings sorted by path, line, col, rule; no line before line 1: build/assemble_report_checked_tests.rs::findings_come_out_sorted_by_path_line_col_rule, ::a_finding_with_no_line_sorts_before_line_one_of_its_path
- same input gives equal reports: ::the_same_input_gives_equal_reports
- the report takes its counts from Counts::of: ::the_report_takes_its_counts_from_counts_of; counting by severity and kind: see Counts::of(...)
- checked approvals decide silencing: ::checked_approvals_control_silencing_and_are_reported
- an exception holds through its expires day and is expired the day after; none never expires: ::an_exception_holds_through_its_expires_day_and_is_expired_the_day_after, ::an_exception_with_no_expires_is_never_expired_and_always_in_force
- the report carries silenced_by_rule, counted from the findings still silenced after keep_new: ::checked_approvals_control_silencing_and_are_reported, ::a_silenced_finding_keep_new_drops_is_not_counted_by_rule; its order and sum: see silenced_by_rule(...)
- not-available and failed sorted, the stderr tail passed through with the outcome's errors after it: ::not_available_and_failed_are_carried_sorted_with_their_tail; the tail: see stderr_tail(...)
- record states and added-line-only findings with a base: ::record_carries_outcome_and_out_of_play_states, ::record_with_base_contains_only_added_line_findings
- watch outcomes reach only the record (they are in no report list or count); their exceptions stay counted: ::watch_finding, ::watch_silenced, ::watch_not_available, ::watch_failed, ::watch_covers_nothing, ::watch_not_applicable, ::watch_exceptions_stay_counted, ::watch_record_with_base_keeps_only_added_lines

## added_since(repo, top, base)
- a failed changes question with a base is ReportError::Vcs with the RepoError: base/added_since_tests.rs::added_since, row "changes fails alone"
- a failed added_lines question is ReportError::Vcs with the RepoError: same test, row "added_lines fails"

## as_head_path(renamed, path)
- a path renamed since the base is its head path; a path not in renamed is kept as is: base/as_head_path_tests.rs::as_head_path_follows_a_rename_and_keeps_other_paths

## top_and_folder(rules, dir, repo, files)
- a failed Repo::top is ReportError::Vcs with that RepoError: base/top_and_folder_tests.rs::top_and_folder_errors
- the rule file's folder refused by Files::resolve_dir is ReportError::Folder whose why is the FileError's text: same test
- the repository top refused is Folder whose why is "cannot resolve the repository top <top>: <error>": same test
- a folder outside the top is Folder whose why is "not inside the repository at <top>": same test

## fold_added_files(lines, changes)
- an added path missing from lines is inserted whole (1..u32::MAX); one already keyed keeps its ranges; changed, deleted and renamed paths, or no changes, insert nothing: base/fold_added_files_tests.rs::added_files_are_folded_in_whole_unless_already_keyed

## fold_untracked(lines, untracked)
- an untracked file is inserted as added whole: base/fold_untracked_tests.rs::an_untracked_file_is_added_whole
- an entry ending in '/' (an untracked nested repository) is returned, in input order, and not inserted: ::entries_ending_in_a_slash_are_returned_in_order_and_not_inserted
- existing added lines are kept; no entries change nothing: ::existing_added_lines_are_kept, ::no_entries_change_nothing

## folder_from_top(top, folder)
- the top itself is the empty path; a folder under the top is the rest of its path: base/folder_from_top_tests.rs::the_top_itself_is_the_empty_path, ::a_folder_under_the_top_is_the_rest_of_its_path
- a folder outside the top, or a sibling sharing its name text, is None: ::a_folder_outside_the_top_is_none, ::a_sibling_sharing_the_name_text_is_none
- on Windows, path forms are compared by prefix kind: ::windows_path_forms_are_compared_by_prefix_kind (cfg(windows))

## in_folder(folder, path)
- a path inside folder is made relative to it, '/'-joined; "" and "." are the top; outside folder is None: base/in_folder_tests.rs::makes_path_relative_to_folder
- a path with a non-UTF-8 file name or folder below folder is None (unix): ::rejects_non_utf8_components_inside_folder

## keep_added(findings, added, under, folder)
- a line inside a range is kept, the range start kept and its half-open end dropped, a line in a second range kept: base/keep_added_tests.rs::a_line_inside_a_range_is_kept, ::the_range_start_is_kept_and_the_half_open_end_is_dropped, ::a_line_in_the_second_range_is_kept
- a path absent from added, or with no ranges, is dropped: ::a_path_absent_from_the_map_is_dropped, ::a_path_with_no_ranges_is_dropped
- folder re-roots the finding path; "" and "." are the top: ::a_folder_re_roots_the_finding_path, ::an_empty_folder_is_the_repository_top, ::a_dot_folder_is_the_repository_top
- a whole new file keeps every line; kept findings keep their order: ::a_range_over_a_whole_new_file_keeps_every_line, ::kept_findings_keep_their_order
- a finding under an under entry is kept at any line, deep paths included, by whole components only, after re-rooting: ::a_finding_under_a_prefix_entry_is_kept_at_any_line, ::a_deep_path_under_a_prefix_entry_is_kept, ::a_sibling_name_sharing_the_prefix_text_is_dropped, ::a_prefix_entry_matches_the_re_rooted_path, ::prefix_and_range_matches_keep_input_order
- a finding with no line is kept when its file gained lines (or is new or under an entry), dropped on an untouched file or one that only lost lines: ::a_finding_with_no_line_is_kept_when_its_file_gained_lines, ::a_finding_with_no_line_under_a_prefix_entry_is_kept
- a git-engine finding is kept whatever its line: ::a_git_finding_is_kept_whatever_its_line

## line_text(bytes, line)
- line n (1-based) split at '\n', a '\r' before it dropped; past the end, or line 0, is empty: base/line_text_tests.rs::extracts_line_text, rows "first line", "crlf line drops carriage return", "past the end", "line zero"

## path_from_top(folder, path)
- path is joined under folder, "." parts dropped ("" and "." are the top): base/path_from_top_tests.rs::paths_are_rooted_at_the_rule_file_folder

## pick_caused(head, base, renamed, added, change_rules)
- per key (rule, path, trimmed line text or none, what with digit runs as '#'), the head findings beyond the base's count are new; added-line findings are picked first, then the last; change findings are kept as they come: base/pick_caused_tests.rs::compares_findings_and_keeps_change_rules
- within one key, report order puts a column of None before Some, then columns ascending: same test, rows "missing column precedes a numbered column", "numbered columns ascend"

## ranges_by_path(added)
- each file's runs become its half-open ranges, as given; a file that only lost lines has none; several paths, or none: base/ranges_by_path_tests.rs::ranges_by_path_preserves_files_and_runs

## uncertain_without_added(findings, changes, added, folder, left_out)
- one entry per (path, rule) for a non-git finding in a changed or renamed file (not added, not deleted) with no or an empty added range; a ranged, added or untracked file, a deleted file, a git finding, and a watch or out-of-play rule give none; renames count; a subfolder rule file re-roots and keeps the finding's path; sorted by path then rule: base/uncertain_without_added_tests.rs::uncertain_without_added_selects_unique_sorted_changed_findings

## slash_joined(path)
- components are joined with '/': base/slash_joined_tests.rs::joins_path_components_with_slashes
- a non-UTF-8 file name or folder gives None (unix): ::rejects_non_utf8_components

## ReportDay::at(wall_secs)
- at the epoch, the date is the text "1970-01-01" and the day is the Date 1970-01-01: build/report_day_at_tests.rs::report_day_at_epoch; the day holding a second: see utc_day(...)

## Counts::of(findings, lengths)
- findings counted by severity and kind, the list lengths carried, skipped and uncertain 0: build/counts_of_tests.rs::findings_are_counted_by_severity_and_kind_and_the_rest_carried

## expired_entry(exception)
- an exception with expires gives its entry (date as YYYY-MM-DD, fields carried); without expires, None: build/expired_entry_tests.rs::an_exception_gives_its_expired_entry_only_with_expires

## stderr_tail(stderr, errors)
- with no errors, the last twenty stderr lines joined with '\n', all when fewer, no trailing newline, empty stays empty: build/stderr_tail_tests.rs::twenty_five_lines_keep_lines_six_to_twenty_five, ::three_lines_are_kept_whole, ::a_trailing_newline_is_not_kept, ::empty_stays_empty
- every errors line follows the stderr tail, uncut, so the tail can pass twenty lines; an empty stderr gives the errors alone: build/stderr_tail_tests.rs::errors_follow_the_stderr_tail_uncut

## watch_ids(rules)
- the ids of watch rules, set-aside rules included, in rule-file order: build/watch_ids_tests.rs::watch_ids_include_set_aside_rules_in_rule_file_order

## ReportError (Display, source)
- Vcs is "git: " and the RepoError's Display text (a stopped or failed message as carried; not a working copy; version control unavailable): error/report_error_display_tests.rs::vcs_is_prefixed_with_git
- Folder names the folder and why: error/report_error_display_tests.rs::folder_names_the_folder_and_why
- Vcs has the RepoError as source; Folder has none: error/report_error_source_tests.rs::vcs_has_the_vcs_error_as_source, ::folder_has_no_source

## out_of_play(rules, no_base, no_files)
- a set-aside rule is not applicable with its reason ("no reason given" when None) and is not dropped: build/out_of_play_tests.rs::a_set_aside_rule_is_not_applicable_with_its_reason_and_not_dropped; the no-reason text: see set_aside_why(...)
- an only_with_base rule is listed and dropped with no base and nowhere with one, flagged or set aside included: ::a_base_only_rule_is_listed_and_dropped_with_no_base_and_nowhere_with_one
- a flagged baseline rule is not applicable with the flag's why and dropped; an own or baseline rule flagged with NO_FILE_UNDER_PATHS_WHY is not applicable; an own rule with another why covers nothing: ::a_flagged_baseline_rule_is_not_applicable_with_the_flag_why_and_dropped, ::own_rule_with_no_file_under_paths_is_not_applicable, ::baseline_rule_with_no_file_under_paths_is_not_applicable, ::own_rule_with_another_why_covers_nothing
- an unflagged rule, or an empty file, is in no list: ::an_unflagged_rule_is_in_no_list
- a flagged id naming no rule is ignored: ::a_flagged_id_naming_no_rule_is_ignored
- the first flag for an id gives the why; a watch rule is listed like any other: ::the_first_flag_for_an_id_gives_the_why
- mixed input in rule-file order, set-aside rules never dropped: ::a_mix_is_listed_in_rule_file_order_with_set_aside_rules_never_dropped

## render_text(report)
- an empty report is only the zero counts line: build/render_text_tests.rs::an_empty_report_is_only_the_zero_counts_line
- a finding's block with and without col, owner and line: ::a_finding_with_col_and_owner_shows_both, ::a_finding_with_no_line_prints_its_path_alone
- after `fix:`, `use: <library>; see <sample>`, `use: <library>`, `see: <sample>`, or nothing (the block unchanged): ::finding_library_and_sample_references_render_in_each_combination
- findings in report order; silenced not listed: ::findings_keep_report_order, ::a_silenced_finding_is_not_listed
- not-available and failed lines (code / no code), not-available first: ::not_available_lines_come_before_failed_lines, ::a_failed_rule_without_a_code_says_no_exit_code
- the engines line: report order, not sorted, version unknown, untested, after failed and before counts: ::the_engines_line_is_not_sorted, ::an_untested_engine_says_untested_after_its_version_text, ::the_engines_line_comes_after_failed_lines_and_before_counts
- not applicable is only counted: ::a_not_applicable_rule_is_only_counted
- skipped, uncertain, covers-nothing, expired and unverified lines in their places: ::skipped_and_uncertain_lines_precede_coverage_and_uncertain_is_counted, ::covers_nothing_lines_keep_report_order, ::covers_nothing_lines_come_after_failed_lines_and_before_the_engines_line, ::expired_lines_come_after_covers_nothing_lines_and_before_the_engines_line, ::unverified_lines_follow_expired_and_precede_engines
- each count in its place: ::the_counts_line_carries_each_count_in_its_place, the unverified count: ::unverified_lines_follow_expired_and_precede_engines, and the uncertain count, 0 and 2: ::skipped_and_uncertain_lines_precede_coverage_and_uncertain_is_counted; settings silencers counted: see Report::with_settings_silenced(...)
- the four nouns agree with 0, 1 and 2: ::counts_line_nouns_agree_with_each_count

## silenced_by_rule(rules, silenced, settings)
- one count per silenced finding by rule, rules with none left out, nothing silenced gives an empty list: exceptions/silenced_by_rule_tests.rs::two_rules_one_silenced_twice, ::a_rule_with_nothing_silenced_is_left_out, ::nothing_silenced_gives_an_empty_list
- rule-file order (a repeated id at its first place), then ids the file lacks in id order; counts add up: ::rules_come_in_rule_file_order_not_alphabetical, ::a_repeated_rule_id_is_counted_once_at_its_first_place, ::ids_the_rule_file_lacks_go_last_in_id_order, ::the_counts_add_up_to_the_silenced_findings
- settings entries add their silenced to their rule: build/report_with_settings_silenced_tests.rs::with_settings_silenced_replaces_contributions_and_keeps_watch_out_of_report_counts, ::with_settings_silenced_orders_known_then_unknown_rule_counts

## split_by_exceptions(rules, findings, day)
- findings with no exception are kept, covered ones silenced with their exception, both in input order: exceptions/split_by_exceptions_tests.rs::mixed_input_keeps_the_input_order_in_both_lists
- no exceptions keep everything: ::no_exceptions_keep_everything

## unverified_of(rules, check)
- one entry per exception of the file matching a check.unverified entry, in rule-file order, with its why and fields (expires as text, "" when none); an entry matching no exception is ignored: exceptions/unverified_of_tests.rs::preserves_rule_file_order_and_verdict_fields

## utc_day(secs)
- the epoch is 1970-01-01; leap days of 400-year centuries and none in other centuries; a day's first and last second; the year's next second: exceptions/utc_day_tests.rs::the_epoch_is_1970_01_01, ::a_leap_day_in_a_400_year_is_found, ::a_century_not_divisible_by_400_has_no_leap_day, ::the_first_and_last_second_of_a_day_give_that_day, ::the_next_second_is_the_next_year, ::a_2026_day
- 9999-12-31 is the last day, and seconds past it give that day: ::the_last_day_held_is_9999_12_31, ::seconds_past_9999_12_31_give_9999_12_31

## utc_date(secs)
- the tuple utc_day gives becomes that Date: exceptions/utc_date_tests.rs::utc_date_gives_the_utc_day_holding_the_second (calendar boundaries, leap day, year ends and the clamp: see utc_day(...))

## rules_record(rules, outcomes, out_of_play, no_files, kept, silenced)
- one record per rule in rule-file order; not applicable first, then covers nothing (why from the first no_files entry), else the first outcome; a rule with no outcome is left out; the rule's kept findings in order and its silenced count: record/rules_record_tests.rs::records_follow_rule_order_states_and_rule_specific_findings
- record findings carry path, line and what, no library or sample: ::record_findings_exclude_library_and_sample

## set_aside_why(rule)
- the rule's own not-applicable reason, or "no reason given": record/set_aside_why_tests.rs::a_set_aside_rule_gives_its_own_reason_or_no_reason_given

## Oid::parse(text)
- accepts what ccvcslib_text::is_full_revision_id accepts and refuses what it refuses (lengths, hex digits, whitespace and non-ASCII are ccvcslib-text's, proven there): oids/oid_parse_tests.rs::a_string_that_is_not_a_full_revision_id_is_refused; 40 and 64 digits accepted: ::uppercase_is_accepted_and_stored_lowercase, oids/oid_as_str_tests.rs::as_str_is_the_lowercase_text
- uppercase accepted and stored lowercase; mixed case equals lowercase: ::uppercase_is_accepted_and_stored_lowercase, ::mixed_case_equals_lowercase
- equal ids in either case are one set member; ids order by text: oids/oid_tests.rs::the_same_id_in_either_case_is_one_set_member, ::ids_order_by_their_text

## Oid::as_str / Display
- the lowercase text, 40 and 64 long: oids/oid_as_str_tests.rs::as_str_is_the_lowercase_text, oids/oid_display_tests.rs::display_writes_the_lowercase_text

## Report::with_settings_silenced(rules, entries)
- empty, mixed, cleared, the same rule twice, repeated and replaced lists; watch kept out of report counts: build/report_with_settings_silenced_tests.rs::with_settings_silenced_replaces_contributions_and_keeps_watch_out_of_report_counts
- known rules then unknown in id order; stale contributions taken back: ::with_settings_silenced_orders_known_then_unknown_rule_counts

## Report::with_skipped(entries)
- replaces only the list, in order, and its count: build/report_with_skipped_tests.rs::with_skipped_replaces_only_the_ordered_list_and_its_count

## Report::with_uncertain(entries)
- empty in gives an empty list and 0; entries sorted by path then rule; appends to entries already held; nothing else changes: build/report_with_uncertain_tests.rs::with_uncertain_appends_sorts_and_counts_without_changing_other_fields

## Report::with_overrides(entries)
- replaces overrides_in_force with entries, sorted by setting then file; counts, exceptions_in_force, the counts line and the exit code unchanged; empty in gives []: build/report_with_overrides_tests.rs::with_overrides_replaces_sorts_and_preserves_other_fields

## Uncertain (serde)
- serialized as rule, engine, path, why: types/uncertain_tests.rs::serializes_uncertain_in_field_order

## OverrideInForce (serde)
- serialized as setting, file: types/override_in_force_tests.rs::override_in_force_serializes_in_field_order
- Report always serializes overrides_in_force right after uncertain, [] with none: build/report_tests.rs::no_base_leaves_base_out_and_keeps_exceptions_in_force_at_zero

## EngineVersion::new / with_tested
- both fields stored as given, tested true: types/engine_version_new_tests.rs::both_fields_are_stored_as_given_and_tested_is_true
- tested set as given, the rest kept, and set back: types/engine_version_with_tested_tests.rs::tested_is_set_as_given_and_the_rest_is_kept
