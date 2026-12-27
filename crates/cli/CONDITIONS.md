# cli

Each function or method in `crates/cli/src/` visible outside its own file (`pub`, `pub(crate)`, `pub(super)`), with one line per condition and the test that checks it (`<path from crates/cli>::<test function>`, then the table row in brackets when the test is a table). A condition no test can reach yet keeps its line, marked `(no test: refactor candidate, <the seam it needs>)`. A public type has no lines of its own; its public methods do.

## absolute_home
- An unset home gives none: `src/app/absolute_home_tests.rs::absolute_home_classifies_home` (`unset`)
- An absolute home gives its path: `src/app/absolute_home_tests.rs::absolute_home_classifies_home` (`absolute`)
- A home that is not absolute is the usage error `<VAR> is not absolute (<value>)` with the fix to set it to an absolute folder: `src/app/absolute_home_tests.rs::absolute_home_classifies_home` (`relative`)

## accept_head_line
- Ruff 0.17.4 names tested line 0.17: `src/accept_head_line_tests.rs::accept_head_line_rows` (`ruff in line`)
- Git 2.56.1 names tested line 2.56: `src/accept_head_line_tests.rs::accept_head_line_rows` (`git in line`)
- Ruff 0.18.0 keeps its version but says untested: `src/accept_head_line_tests.rs::accept_head_line_rows` (`ruff in no line`)
- A failed probe shows its error text as untested: `src/accept_head_line_tests.rs::accept_head_line_rows` (`not read`)
- Error text matching a tested version still says untested: `src/accept_head_line_tests.rs::accept_head_line_rows` (`err text a version`)
- An empty version word shows nothing before untested: `src/accept_head_line_tests.rs::accept_head_line_rows` (`empty version`)

## accept_row
- A matching version gives `ruff|0.17|0.17.4|0.17` without a newline: `src/accept_row_tests.rs::accept_row_rows` (`in line`)
- An unmatched version keeps the word and ends in `untested`: `src/accept_row_tests.rs::accept_row_rows` (`in no line`)
- A probe error gives `unreadable|untested`: `src/accept_row_tests.rs::accept_row_rows` (`not read`)
- An absent engine gives `none|untested`: `src/accept_row_tests.rs::accept_row_rows` (`not available`)
- A vertical bar makes the version unreadable and untested: `src/accept_row_tests.rs::accept_row_rows` (`word with bar`)
- A newline makes the version unreadable and untested: `src/accept_row_tests.rs::accept_row_rows` (`word with newline`)
- A carriage return makes the version unreadable and untested: `src/accept_row_tests.rs::accept_row_rows` (`word with return`)
- An engine with no tested lines has an empty second field: `src/accept_row_tests.rs::accept_row_rows` (`no lines`)
- Each engine row has four fields and lists its tested lines joined by commas: `tests/validation/write_head_once_lines.rs::write_head_into_writes_one_tested_lines_row_per_engine_matching_the_head`
- An empty version word leaves the version field empty and says untested: `src/accept_row_tests.rs::accept_row_rows` (`empty version`)

## append_block
- Terminate an unfinished last line before the blank separator and new rule: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`appended after a file with comments and no last line ending`)
- Follow a terminated line with one blank line and use CRLF throughout the block: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`CRLF kept`)
- Separate an appended override from the baseline with a blank line: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a set's rule with no override gets one`)
- Append the first rule without a leading blank line: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`first rule in an empty file`)

## append_log
- Empty log accepts an oversized line without rotating: `src/home_files/integration/append_log_tests.rs::append_log_boundaries_and_blocked_rotation` (`empty_over_bound`)
- Exact fit including the newline appends without rotating: `src/home_files/integration/append_log_tests.rs::append_log_boundaries_and_blocked_rotation` (`exact_fit`)
- Newline alone pushes the log over the bound and triggers rotation: `src/home_files/integration/append_log_tests.rs::append_log_boundaries_and_blocked_rotation` (`newline_over_bound`)
- Directory at `.1` stays in place and the log stays unchanged: `src/home_files/integration/append_log_tests.rs::append_log_boundaries_and_blocked_rotation` (`rotation_target_directory`)
- Failed rename leaves the log unchanged and creates no `.1`: `src/home_files/integration/append_log_tests.rs::append_log_keeps_a_full_log_when_the_rename_fails`
- Missing folders and log get the first line with a newline: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_creates_folders_and_writes_line_with_newline`
- Below the bound both lines stay in order: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_appends_two_lines_in_order`
- First line may exceed the bound: `src/home_files/integration/append_log_tests.rs::append_log_boundaries_and_blocked_rotation` (`empty_over_bound`)
- Overfull log moves to `.1` and the new line starts a fresh file: `src/app/integration/state_bound_tests.rs::state_bound_rotates_savings_and_replaces_the_older_file` (`2`)
- Next rotation replaces the regular `.1` file: `src/app/integration/state_bound_tests.rs::state_bound_rotates_savings_and_replaces_the_older_file` (`3`)
- Link at `.1` prevents both rotation and append without touching the target: `src/app/integration/state_bound_tests.rs::state_bound_refuses_rotation_onto_a_link` (cfg(unix))
- Directory at the log path remains empty: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_directory_at_log_path_remains_empty`
- Linked log and its target stay unchanged: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_does_not_follow_log_link_to_existing_file` (cfg(unix))

## append_savings_log
- First write creates `.local/state/cctao/savings.jsonl` and terminates the line with LF: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_creates_folders_and_writes_line_with_newline`
- Later write appends in order: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_appends_two_lines_in_order`
- Supplied byte bound rotates savings into `savings.jsonl.1`: `src/app/integration/state_bound_tests.rs::state_bound_rotates_savings_and_replaces_the_older_file` (`2`)
- Absent home writes nothing: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_absent_or_empty_home_does_nothing`
- Empty home creates no local state in the working directory: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_absent_or_empty_home_does_nothing`
- File at `.local` stays unchanged and no log appears: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_unwritable_path_is_silent_and_unchanged`
- File at `state` stays unchanged: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_file_at_state_path_is_unchanged`
- File at `cctao` stays unchanged: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_file_at_cctao_path_is_unchanged`
- Directory at the log path stays empty: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_directory_at_log_path_remains_empty`
- With `records_through_links`, a folder link on the way is followed: `src/home_files/integration/records_through_links_tests.rs::append_savings_log_folder_links` (`local`, `state`, `cctao`)
- With `records_through_links`, a log link appends to the reached file: `src/home_files/integration/records_through_links_tests.rs::append_savings_log_file_links` (`append`)
- With `records_through_links`, rotation is beside the reached file: `src/home_files/integration/records_through_links_tests.rs::append_savings_log_file_links` (`rotation`)
- With `records_through_links`, a dangling link, directory target or blocked rotation writes nothing: `src/home_files/integration/records_through_links_tests.rs::append_savings_log_file_links` (`dangling`, `directory`, `blocked_rotation`)
- By default a link at `.local` leaves the target empty: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_does_not_follow_local_folder_link`
- Link at `state` leaves the target empty: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_does_not_follow_state_folder_link`
- Link at `cctao` leaves the target empty: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_does_not_follow_cctao_folder_link`
- Log link stays in place without changing its target: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_does_not_follow_log_link_to_existing_file` (cfg(unix))
- Dangling log link stays in place without creating its target: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_does_not_follow_dangling_log_link` (cfg(unix))

## append_session_keys
- Empty key list creates no store and skips the idle sweep: `src/home_files/integration/append_session_keys_tests.rs::append_session_keys_cases` (`empty_no_sweep`)
- Invalid session name creates no store and skips the idle sweep: `src/home_files/integration/append_session_keys_tests.rs::append_session_keys_cases` (`invalid_name`)
- Each key gets its own newline-terminated line in input order: `src/home_files/integration/append_session_keys_tests.rs::append_session_keys_cases` (`separate_lines`)
- Exact fit keeps the existing key and appends the new one: `src/home_files/integration/append_session_keys_tests.rs::append_session_keys_cases` (`exact_fit`)
- Failed removal of an overfull store still permits the append: `src/home_files/integration/append_session_keys_tests.rs::append_session_keys_failed_removal_still_appends` (cfg(unix))
- First key creates the session store: `src/app/integration/run_check_home_tests.rs::session_store_tracks_first_repeat_and_changed_file` (`first`)
- A changed input adds a second key: `src/app/integration/run_check_home_tests.rs::session_store_tracks_first_repeat_and_changed_file` (`changed`)
- Changed settings add a third key: `src/app/integration/run_check_home_tests.rs::session_store_tracks_first_repeat_and_changed_file` (`config`)
- Only the selected session gets a keys file: `src/app/integration/run_check_home_tests.rs::cctao_session_wins_for_keys_and_log`
- Overfull store restarts with just the fresh key: `src/app/integration/state_bound_tests.rs::state_bound_restarts_an_overfull_session_keys_file`
- Successful append sweeps another idle store: `src/app/integration/state_bound_tests.rs::state_bound_sweeps_only_other_idle_session_keys` (`old.keys`)
- Directory at the keys path prevents the sweep: `src/app/integration/state_bound_tests.rs::state_bound_keeps_idle_keys_when_the_keys_append_is_refused`
- Blocked sessions folder leaves no stored keys: `src/app/integration/run_check_home_tests.rs::session_keys_count_each_readable_run_once` (`blocked store`)
- With `records_through_links`, a folder link on the way is followed: `src/home_files/integration/records_through_links_tests.rs::append_session_keys_folder_links` (`local`, `state`, `cctao`, `sessions`)
- With `records_through_links`, a keys link appends to the reached file: `src/home_files/integration/records_through_links_tests.rs::append_session_keys_file_links` (`append`)
- With `records_through_links`, an overfull store restarts at the target and keeps the link: `src/home_files/integration/records_through_links_tests.rs::append_session_keys_file_links` (`restart`)
- With `records_through_links` set, a session-keys file that is a link reaching nothing gets nothing written: the target is not made, the link stays a link, and no other file appears: `src/home_files/integration/records_through_links_tests.rs::append_session_keys_file_links` (`dangling`)
- By default a linked store leaves the target unchanged: `src/app/integration/run_check_home_tests.rs::session_store_link_is_never_followed` (cfg(unix))

## append_telemetry
- Absent home writes no log under the home folder: `src/app/integration/append_telemetry_tests.rs::unavailable_destination_or_repository` (`unset`)
- Empty home writes no log under the home folder: `src/app/integration/append_telemetry_tests.rs::unavailable_destination_or_repository` (`empty`)
- Missing repository top suppresses logging: `src/app/integration/append_telemetry_tests.rs::missing_repository_top_suppresses_logging`
- First-parent root names the file containing HEAD, version, exit zero and arrays for engines and rules: `tests/world/telemetry_real.rs::merged_history_records_first_parent_root_and_fields`
- Unborn HEAD writes nothing: `tests/world/telemetry_real.rs::unborn_head_writes_no_telemetry`
- A symlink at the log file leaves output and target unchanged: `tests/world/telemetry_real.rs::symlink_file_is_refused` (cfg(unix))
- Failure resolving ancestor suppresses line: `src/app/integration/append_telemetry_tests.rs::conditions_failed_ancestor`

## append_telemetry_line
- Exceeding the supplied bound moves the prior record to `.jsonl.1` and starts `.jsonl` with the new line: `src/home_files/integration/append_telemetry_line_tests.rs::append_telemetry_line_rotates_at_supplied_bound`
- First record goes to `.local/state/cctao/telemetry/<root>.jsonl` with a newline: `tests/world/telemetry_real.rs::merged_history_records_first_parent_root_and_fields`
- Two worktrees sharing a root append to one file in check order: `tests/world/telemetry_real.rs::worktrees_append_to_the_same_file`
- With `records_through_links`, a folder link on the way is followed: `src/home_files/integration/records_through_links_tests.rs::append_telemetry_line_folder_links` (`local`, `state`, `cctao`, `telemetry`)
- With `records_through_links`, a log link appends to the reached file: `src/home_files/integration/records_through_links_tests.rs::append_telemetry_line_file_links` (`append`)
- With `records_through_links`, rotation is beside the reached file: `src/home_files/integration/records_through_links_tests.rs::append_telemetry_line_file_links` (`rotation`)
- With `records_through_links` set, a `telemetry/root.jsonl` file that is a link reaching nothing gets nothing written: the target is not made, the link stays a link, and no other file appears: `src/home_files/integration/records_through_links_tests.rs::append_telemetry_line_file_links` (`dangling`)
- By default a linked destination leaves target and command output unchanged: `tests/world/telemetry_real.rs::symlink_file_is_refused` (cfg(unix))

## append_under_home
- Absent home writes nothing: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_absent_or_empty_home_does_nothing`
- Empty home creates no `.local` in the working directory: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_absent_or_empty_home_does_nothing`
- Successful append lets the caller sweep idle keys: `src/app/integration/state_bound_tests.rs::state_bound_sweeps_only_other_idle_session_keys` (`old.keys`)
- Failed append prevents the caller from sweeping idle keys: `src/app/integration/state_bound_tests.rs::state_bound_keeps_idle_keys_when_the_keys_append_is_refused`

## apply_gain
- Add config alone and record the rule’s config change: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`config alone: after the rule's last key line, before its comments and its [rule.params] table`)
- Write and report config before the new ignore line: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`config then params, after a last line with no ending`)
- Write and report both missing params on the matching rule: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`own rule with no params: lines after its last key`)
- Keep existing ignores first and append only new codes: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`union into a one-line params.ignore, comment kept`)
- Extend an existing glob’s codes and append a new glob: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a [rule.params] table: per glob union, then a new key in it`)
- Update the existing baseline override without losing its exclusion: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a set's rule with an override`)
- Append and report a new override for a baseline rule with none: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a set's rule with no override gets one`)
- Propagate refusal of inline params: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`inline params refused`)
- Propagate refusal of a multiline ignore value: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a value across lines refused`)
- Reject a gain naming an absent own rule: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`gain for an absent rule`)
- Reject an existing ignore string instead of a list: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`ignore is a string`)
- Reject an existing per-file array instead of a table: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`per-file ignores is an array`)
- Reject a per-file table whose glob maps to a string instead of a list: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`per-file glob has a string value`)

## apply_install
- Make the binary's and skill's missing parent folders through the files port: `src/install/disk/apply_install_tests.rs::apply_install_creates_and_records_missing_folders` (`made`)
- Copy the executable bytes to an independent regular file: `tests/install/placement.rs::places_executable_with_source_bytes`
- Report the placed binary by path: `tests/install/placement.rs::places_executable_with_source_bytes`
- Place only the platform's cctao executable in bin: `tests/install/placement.rs::default_install_places_only_cctao`
- No placement leaves bin absent: `tests/install/placement.rs::no_place_skips_placement`
- Keep an unrecorded binary and report its path: `tests/install/placement.rs::foreign_file_at_binary_path_is_kept`
- Keep an unrecorded skill and report its path: `tests/install/harnesses.rs::foreign_file_at_skill_path_is_kept`
- Replace both recorded files on reinstall: `tests/install/harnesses.rs::reinstall_replaces_what_install_placed`
- Write the skill text for both selected harnesses: `tests/install/harnesses.rs::yes_wires_every_detected_harness_with_the_skill_text`
- Write a local skill in the project instead of home: `tests/install/harnesses.rs::local_wires_project_instead_of_home`
- Report the wired skill and include it among new files even if recording fails: `tests/install/record.rs::reinstall_failed_record_names_new_skill_paths_as_uncovered`
- Set binary mode 0755 and skill mode 0644 under a permissive mask: `tests/install/end_modes.rs::installed_modes_do_not_depend_on_umask` (`002`) (cfg(unix))
- Set binary mode 0755 and skill mode 0644 under a restrictive mask: `tests/install/end_modes.rs::installed_modes_do_not_depend_on_umask` (`077`) (cfg(unix))
- Leave a symlink at the fixed temporary name and its target untouched: `tests/install/placement.rs::a_symlink_at_the_old_temp_name_is_not_followed` (cfg(unix))
- Skip an occupied first temporary name without following its link: `tests/install/placement.rs::a_symlink_at_the_first_temp_name_is_not_followed_and_install_moves_on` (cfg(unix))
- Report a missing source executable by path: `src/app/integration/run_install_tests.rs::conditions_application_error_first` (cfg(unix))
- Replacing a directory fails without leaving a temporary file: `tests/install/placement.rs::failed_reinstall_cleans_up_the_temporary_file`
- A blocked skill parent fails after the binary is copied: `src/app/integration/run_install_tests.rs::install_reports_output_failure`
- A failed skill write stops wiring later harnesses: `tests/install/harnesses.rs::a_failed_skill_write_stops_wiring_later_harnesses` (cfg(unix))
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## apply_uninstall
- Remove recorded files and empty folders without disturbing pre-existing contents: `tests/install/uninstall.rs::uninstall_restores_home_snapshot_and_preserves_preexisting_bin`
- Remove the bin folder made by install: `tests/install/uninstall.rs::uninstall_removes_bin_directory_created_by_install`
- Remove a recorded legacy Cursor skill and the record: `tests/install/uninstall.rs::uninstall_removes_recorded_legacy_cursor_skill`
- Report the binary removal by path: `tests/install/uninstall.rs::uninstall_removes_only_the_link_at_the_binary_path` (`recorded file`)
- Report the record removal by path: `tests/install/uninstall.rs::a_failed_state_folder_removal_names_the_state_folder`
- File failure stops before the running binary and record: `tests/install/uninstall.rs::a_failed_file_removal_before_the_running_binary_keeps_it_and_the_record`
- Folder failure after binary removal leaves the record: `tests/install/uninstall.rs::a_failed_folder_removal_after_the_running_binary_names_the_record_and_remaining_folders`
- State folder failure leaves the record removed: `tests/install/uninstall.rs::a_failed_state_folder_removal_names_the_state_folder`
- Failure removing .local leaves the state folder removed: `tests/install/uninstall.rs::a_failed_local_folder_removal_names_the_remaining_folder` (cfg(unix))
- a file the record does not name is left in place: `tests/install/uninstall.rs::a_user_tm_in_the_bin_folder_survives_install_and_uninstall`
- A missing recorded file is skipped without a removal line: `tests/install/uninstall.rs::uninstall_skips_recorded_paths_that_do_not_match_or_are_not_empty` (`missing file`)
- A directory at a recorded file path is kept without a removal line: `tests/install/uninstall.rs::uninstall_skips_recorded_paths_that_do_not_match_or_are_not_empty` (`directory at file`)
- A recorded symlink is removed by its own path and its target survives: `tests/install/uninstall.rs::uninstall_removes_only_the_link_at_the_binary_path` (`recorded file`) (cfg(unix))
- A missing recorded folder is skipped without a removal line: `tests/install/uninstall.rs::uninstall_skips_recorded_paths_that_do_not_match_or_are_not_empty` (`missing folder`)
- A file at a recorded folder path is kept: `tests/install/uninstall.rs::uninstall_skips_recorded_paths_that_do_not_match_or_are_not_empty` (`file at folder`)
- A recorded folder containing an unrelated file is kept with its contents unchanged: `tests/install/uninstall.rs::uninstall_skips_recorded_paths_that_do_not_match_or_are_not_empty` (`nonempty folder`)
- Failure to list a recorded folder propagates the permission error and leaves the record: `tests/install/uninstall.rs::uninstall_reports_permission_errors_and_keeps_the_record` (`unreadable folder`) (cfg(unix))
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## approval_check_at
- A present base rule file without approvals gives the default approval check without looking up HEAD: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`base file present, no [approvals]`)
- Governing author approvals with no exception brought give a checked result with author recorded and nothing unverified: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`base [approvals] by author, no exception brought`)
- Missing base file and no policy return unchecked without HEAD: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`base file missing, no [approvals]`)
- Label invalid base with revision: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`base file not TOML`)
- Bad base encoding is a usage error: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`base not UTF-8`)
- Reject dash prefix before git: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`a -x.toml name`)
- Blob error names git cause and revision: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`blob_at's git error`)
- Apply base policy and record mismatch: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`base [approvals] by author, one exception brought by another author`)
- Changed approver triggers verification: `src/app/approval_check_at_tests.rs::approval_check_at_reads_the_base_as_loosened_does_and_checks_the_brought_exceptions` (`only the approver changed, by another author`)
- Non-UTF-8 name refused with --base remedy: `src/app/integration/approval_check_of_tests.rs::invalid_rule_names` (cfg(unix))
- Verified exception omitted from failures: `tests/world/approvals_real.rs::author_approver_ignores_case`
- Signature policy reports unsigned commit: `tests/world/approvals_real.rs::unsigned_is_not_verified`
- Bare file name uses current folder: `src/app/integration/approval_check_at_tests.rs::conditions_approval_errors`
- HEAD lookup error reported: `src/app/integration/approval_check_at_tests.rs::conditions_approval_errors` (`lookup-error`)
- Missing HEAD under policy refused: `src/app/integration/approval_check_at_tests.rs::conditions_approval_errors` (`HEAD names no commit`)
- History failure reported: `src/app/integration/approval_check_at_tests.rs::conditions_approval_errors` (`history-error`)
- Signature read error reported: `src/app/integration/approval_check_at_tests.rs::conditions_approval_errors` (`signature-error`)

## approval_check_of
- Preserve policy and skip verification: `src/app/approval_check_of_tests.rs::approval_check_of_rows` (`no base: by from the rule file, nothing checked`)
- Pass path, oid and revision for verification: `src/app/approval_check_of_tests.rs::approval_check_of_rows` (`a base: the seam's answer`)
- No policy or base returns default: `src/app/integration/approval_check_of_tests.rs::real_approval_errors`
- Absent revision defaults to empty: `src/app/integration/approval_check_of_tests.rs::real_approval_errors` (`''`)
- Named base propagates approval error: `src/app/integration/approval_check_of_tests.rs::real_approval_errors` (`'old'`)

## approval_verdict
- Matching author verifies: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`author is the approver`)
- Ignore ASCII case: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`author in another case`)
- Mismatch names both emails: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`author is someone else`)
- Author mode ignores signature: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`author ignores a signature`)
- No signature fails: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`no signature read`)
- Extract bracketed email: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`good, signer Name <email>`)
- Accept bare email ignoring case: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`good, signer a bare email`)
- Name mismatched signer: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`good, another signer`)
- Compare unparsed signer literally: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`good, signer with no email`)
- Reject missing signer: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`good, no signer`)
- Reject untrusted signature: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`unknown validity`)
- Reject expired signature: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`expired signature`)
- Reject expired key: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`expired key`)
- Reject revoked key: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`revoked key`)
- Reject bad signature: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`bad`)
- Reject unverifiable signature: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`cannot check`)
- Reject unsigned commit: `src/app/approval_verdict_tests.rs::approval_verdict_verifies_the_approvers_commit_and_says_why_not` (`unsigned`)

## availability_at
- Resolved folder returns the engine's availability: `src/app/integration/availability_at_tests.rs::availability_at_answers_without_a_path_lookup`
- Missing folder returns NotAvailable with the resolution error: `src/app/integration/availability_at_tests.rs::availability_at_answers_without_a_path_lookup`

## base_compared
- Collect findings in order without changing head: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`findings on the base, in run order`)
- No runs leave head alone: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`no base runs`)
- Clean is not failed: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`a base run with no findings`)
- Replace matching head outcome with base failure and stderr: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`a failed base run with no errors`)
- A failed base run's error lines follow a line naming the base, each unchanged: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`a failed base run with errors: a line naming the base, then each line unchanged`)
- Unavailable becomes failure with reason: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`a base run not available`)
- Ignore unmatched base id: `src/app/base_compared_tests.rs::base_compared_gives_the_base_findings_and_fails_a_rule_whose_base_run_did_not_end_in_findings` (`a base run of an id the head lacks`)

## base_ids
- Select nonempty findings: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`a run with a finding`)
- Skip clean: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`a run with no finding`)
- Skip failed: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`a failed run`)
- Skip unavailable: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`a run not available`)
- Exclude git: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`a git run`)
- Exclude count rules: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`an ast-grep count-mode run`)
- Keep run order: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`run order, not rule-file order`)
- Empty input selects nothing: `src/app/base_ids_tests.rs::base_ids_are_the_runs_with_findings_but_the_change_rules_in_run_order` (`no runs`)

## base_rule_file_from_bytes
- Parse valid rules in given folder: `src/app/base_rule_file_from_bytes_tests.rs::base_rule_file_from_bytes_reads_refuses_or_labels_the_problems` (`UTF-8 that parses`)
- Name file, revision and option to omit: `src/app/base_rule_file_from_bytes_tests.rs::base_rule_file_from_bytes_reads_refuses_or_labels_the_problems` (`not UTF-8`)
- Label syntax problems with revision: `src/app/base_rule_file_from_bytes_tests.rs::base_rule_file_from_bytes_reads_refuses_or_labels_the_problems` (`not TOML`)
- Label semantic problems with revision: `src/app/base_rule_file_from_bytes_tests.rs::base_rule_file_from_bytes_reads_refuses_or_labels_the_problems` (`TOML that fails the rule-file check`)

## base_usage_error
- Preserve what and fix under Usage: `src/app/base_usage_error_tests.rs::base_usage_error_carries_what_and_fix_as_written`

## baseline_exit
- No results exit 0: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`no rules`)
- All holds exit 0: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`all hold`)
- Broken exits 1: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`one broken`)
- Unavailable exits 3: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`one not available`)
- Broken beats unavailable: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`broken outranks not available`)
- Inapplicable exits 3: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`one not applicable`)
- Broken beats inapplicable: `src/output/baseline_exit_tests.rs::baseline_exit_codes` (`broken outranks not applicable`)

## baseline_json
- Empty array and all zero counts: `src/output/baseline_json_tests.rs::baseline_json_object` (`no rules`)
- Rule identity and engine follow input order: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- Holds has null why: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- Broken retains its reason: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- Unavailable uses not_available and retains reason: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- Inapplicable uses not_applicable and retains reason: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- Count rules and each overall verdict, not cases: `src/output/baseline_json_tests.rs::baseline_json_object` (`mixed, in the order given`)
- ESC, NUL and CR in set are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/baseline_json_tests.rs::baseline_json_escapes_control_characters` (`esc in set`, `nul in set`, `cr in set`)
- ESC, NUL and CR in rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/baseline_json_tests.rs::baseline_json_escapes_control_characters` (`esc in rule`, `nul in rule`, `cr in rule`)
- ESC, NUL and CR in why are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/baseline_json_tests.rs::baseline_json_escapes_control_characters` (`esc in why`, `nul in why`, `cr in why`)
- ESC, NUL and CR in not_available why are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/baseline_json_tests.rs::baseline_json_escapes_control_characters` (`esc in not_available why`, `nul in not_available why`, `cr in not_available why`)
- ESC, NUL and CR in not_applicable why are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/baseline_json_tests.rs::baseline_json_escapes_control_characters` (`esc in not_applicable why`, `nul in not_applicable why`, `cr in not_applicable why`)
- ESC, NUL, CR, DEL and U+009B in a not-available why inside the exit-3 next are written as `\u001b`, `\u0000`, `\r`, `\u007f` and `\u009b`, never raw, and parse back, as does the failing why: `src/app/run_baseline_test_tests.rs::json_next_escapes_not_available_why` (`esc in next why`, `nul in next why`, `cr in next why`, `del in next why`, `csi in next why`)

## baseline_next
- Exit 0 needs no action: `src/output/baseline_next_tests.rs::baseline_next_text` (`nothing to do`)
- Exit 1 directs repair: `src/output/baseline_next_tests.rs::baseline_next_text` (`broken`)
- Exit 3 installs distinct missing engines in first order, skipping holds: `src/output/baseline_next_tests.rs::baseline_next_text` (`each engine once, in first-named order, skipping rules that hold`)
- Inapplicable alone points to reasons: `src/output/baseline_next_tests.rs::baseline_next_text` (`not applicable only`)
- Install before pointing to skipped rules: `src/output/baseline_next_tests.rs::baseline_next_text` (`not applicable and not available: both parts, install first`)
- Unknown check repeats its reason only once across cases: `src/output/baseline_next_tests.rs::baseline_next_text` (`unknown check only: the why itself, no install`)
- Install before reasons before skipped pointer: `src/output/baseline_next_tests.rs::baseline_next_text` (`absent, unknown check and not applicable: install, then the why, then the pointer`)
- Missing clippy-driver installs clippy: `src/output/baseline_next_tests.rs::baseline_next_text` (`EngineNotOnPath, clippy's own clippy-driver missing: install clippy`)
- Engine cause drives install regardless of wording: `src/output/baseline_next_tests.rs::baseline_next_text` (`EngineNotOnPath with a why that is not the PATH sentence: install ruff`)
- Passing case alone can request install: `src/output/baseline_next_tests.rs::baseline_next_text` (`failing case holds, passing case EngineNotOnPath: the passing case alone asks for the install`)
- Missing cargo gives reason, not install: `src/output/baseline_next_tests.rs::baseline_next_text` (`HelperNotOnPath, clippy's helper cargo missing: the why itself, no install`)
- Helper cause overrides apparent engine absence: `src/output/baseline_next_tests.rs::baseline_next_text` (`HelperNotOnPath whose why names the engine's program: the why itself, no install`)
- Unclassified reason passes through: `src/output/baseline_next_tests.rs::baseline_next_text` (`no cause: the why itself, no install`)
- Other cause gives reason only: `src/output/baseline_next_tests.rs::baseline_next_text` (`Other, no Cargo project: the why itself, no install`)
- Other exit points to output: `src/output/baseline_next_tests.rs::baseline_next_text` (`unrecognized exit`)
- Exit 3 without results gives empty text: `src/output/baseline_next_tests.rs::baseline_next_text` (`no skipped results`)
- Ignore unavailable cases of inapplicable rules: `src/output/baseline_next_tests.rs::baseline_next_text` (`only unavailable verdicts contribute causes, in case order`)
- Keep distinct reasons failing first: `src/output/baseline_next_tests.rs::baseline_next_text` (`only unavailable verdicts contribute causes, in case order`)

## baseline_text
- No results give only zero counts: `src/output/baseline_text_tests.rs::baseline_text_lines` (`no rules`)
- Print set, rule, engine and verdict in order: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)
- Suppress holding cases: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)
- Broken cases include reasons failing first: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)
- Unavailable cases include reasons even under broken rules: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)
- Inapplicable cases include reasons: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)
- End with counts by rule verdict and newline: `src/output/baseline_text_tests.rs::baseline_text_lines` (`mixed, in the order given`)

## BaselineRuleResult::verdict
- Both holds give holds: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`both hold`)
- Failing broken suffices: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`failing broken`)
- Passing broken suffices: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`passing broken`)
- Failing unavailable suffices: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`failing not available`)
- Passing unavailable suffices: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`passing not available`)
- Passing broken beats unavailable: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`broken beside not available`)
- Failing broken beats unavailable: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`not available beside broken`)
- Failing inapplicable suffices: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`failing not applicable`)
- Passing inapplicable beats unavailable: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`not applicable beside not available`)
- Broken beats inapplicable: `src/output/baseline_rule_result_verdict_tests.rs::verdict` (`broken beside not applicable`)

## BaselineWorld::real
- Allocate distinct empty temporary repositories: `tests/world/baseline_world_real.rs::make_folder_creates_distinct_empty_git_folders`
- Create parents and preserve contents: `tests/world/baseline_world_real.rs::write_file_creates_parents_and_writes_text`
- Remove populated case folder: `tests/world/baseline_world_real.rs::remove_folder_removes_everything`
- Resolve known set: `tests/world/baseline_world_real.rs::rules_of_resolves_and_rejects_sets`
- Reject unknown set: `tests/world/baseline_world_real.rs::rules_of_resolves_and_rejects_sets`
- Default selection uses ready sets: `tests/world/baseline_world_real.rs::real_sets_default_reads_ready_only`
- Commit case base and run change rule: `tests/world/baseline_change_real.rs::baseline_change_real_holds_test_ratio_against_each_base`
- Parent creation failure propagated: `src/app/integration/baseline_world_real_tests.rs::baseline_io_failures`
- File write failure propagated: `src/app/integration/baseline_world_real_tests.rs::baseline_io_failures`
- Removal failure propagated: `src/app/integration/baseline_world_real_tests.rs::baseline_io_failures`
- Stage failure names git add: `src/app/integration/baseline_world_real_tests.rs::baseline_io_failures`
- Commit error after staging identifies git commit: `src/app/integration/baseline_world_real_tests.rs::conditions_commit_lock`

## cannot
- Install path refusal preserves reason and next step with exit one: `src/app/cannot_tests.rs::an_unrecordable_path_refusal_is_written_as_given_and_returns_1`
- Install disk failure gets the install prefix and retry guidance: `src/app/cannot_tests.rs::a_disk_error_is_written_after_the_prefix_and_returns_1`
- Uninstall with the record kept returns one with the retry step: `src/app/cannot_tests.rs::with_the_record_kept_it_writes_the_error_and_run_uninstall_again`
- Uninstall with the record removed returns one with the manual cleanup step: `src/app/cannot_tests.rs::with_the_record_removed_it_writes_the_error_and_the_by_hand_step`
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## cannot_read_cwd
- Controls in the error are escaped: `src/app/cannot_read_cwd_tests.rs::cannot_read_cwd_escapes_controls_in_the_error` (`controls`)
- Plain error text is the line unchanged: `src/app/cannot_read_cwd_tests.rs::cannot_read_cwd_escapes_controls_in_the_error` (`plain text`)

## cannot_write_report
- Write the report error and its cause to stderr with a final newline and return 2: `src/app/cannot_write_report_tests.rs::cannot_write_report_rows`
- Return 2 even when stderr also fails: `src/app/cannot_write_report_tests.rs::cannot_write_report_rows`, `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure`
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## canonical_folder
- Existing folder with a parent segment resolves to its canonical path: `src/app/integration/canonical_folder_tests.rs::canonical_folder_rows` (`existing folder with parent segment`)
- Missing folder reports the original argument and I/O error: `src/app/integration/canonical_folder_tests.rs::canonical_folder_rows` (`missing folder names the original argument and error`)

## carry
- Apply continuation once: `src/app/carry_tests.rs::carry_rows` (`read`)
- Propagate absence without continuation: `src/app/carry_tests.rs::carry_rows` (`missing`)
- Preserve refusal without continuation: `src/app/carry_tests.rs::carry_rows` (`not read`)

## case_path
- Join simple name: `src/app/case_path_tests.rs::case_path_rows` (`a.py`)
- Join backslash components: `src/app/case_path_tests.rs::case_path_rows` (`src\a.rs`)
- Skip dots and empty parts: `src/app/case_path_tests.rs::case_path_rows` (`src//./a.rs`)
- Dot stays at folder: `src/app/case_path_tests.rs::case_path_rows` (`.`)
- Trailing separator with no components stays at folder: `src/app/case_path_tests.rs::case_path_rows` (`./`)
- Propagate traversal error: `src/app/case_path_tests.rs::case_path_rows` (`../escape.py`)

## case_rel_path
- Reject slash root: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`/etc/x`)
- Reject backslash root: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`\x`)
- Reject drive relative: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`C:x`)
- Reject rooted lowercase drive: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`c:\x`)
- Reject lone parent: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`..`)
- Reject leading parent: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`../escape.py`)
- Reject interior parents: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`a/../../b`)
- Reject backslash traversal: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`a\..\b`)
- Reject empty name: `src/app/case_rel_path_tests.rs::case_rel_path_rows`
- Keep simple name: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`a.py`)
- Preserve slash components: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`src/a.rs`)
- Normalize backslashes: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`src\a.rs`)
- Remove leading dot: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`./a.py`)
- Collapse separators and dots: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`src//./a.rs`)
- Dot gives empty text: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`.`)
- Embedded dots allowed: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`a..b.py`)
- Colon after longer prefix allowed: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`ab:c.rs`)
- Only alphabetic drives forbidden: `src/app/case_rel_path_tests.rs::case_rel_path_rows` (`1:x`)

## case_rule
- Use failing values and clear not-applicable: `src/app/case_rule_tests.rs::case_rule_rows` (`failing case adds a param the rule lacks`)
- Overlay values while keeping other defaults: `src/app/case_rule_tests.rs::case_rule_rows` (`case wins on a shared key, the rule's other key kept`)
- Use passing values: `src/app/case_rule_tests.rs::case_rule_rows` (`passing case uses passing_params`)
- List all missing names: `src/app/case_rule_tests.rs::case_rule_rows` (`two required params, the case gives neither`)
- Require case value despite default: `src/app/case_rule_tests.rs::case_rule_rows` (`a default in the rule's params does not satisfy a required param`)
- Keep defaults and clear not-applicable: `src/app/case_rule_tests.rs::case_rule_rows` (`no required params, no case params`)

## char_count
- Empty text counts zero: `src/app/char_count_tests.rs::char_count_counts_scalar_values`
- Count ASCII scalars: `src/app/char_count_tests.rs::char_count_counts_scalar_values` (`abc`)
- Multibyte scalar counts once: `src/app/char_count_tests.rs::char_count_counts_scalar_values` (`é`)
- Mixed widths count scalars not bytes: `src/app/char_count_tests.rs::char_count_counts_scalar_values` (`café`)

## check_body
- A bad override key or value gives a `[refusal_overrides]` line naming the key and problem: `src/app/integration/check_overrides_tests.rs::check_body` (`bad key`, `bad value`)
- A config inside the current folder without a git top gives a not-applied line only if the table is present: `src/app/integration/check_overrides_tests.rs::check_body` (`inside`, `no table inside`)
- The repository is the git top even above the current folder; without one, both the current folder and the rule file's folder count: `src/app/integration/check_overrides_tests.rs::check_body_rejects_config_inside_git_top_or_rule_folder` (`git top above current folder`, `rule folder outside current folder`)
- Each setting in force gives `override in force: <setting> (<config>)` in text and a `setting` and `file` entry in JSON `overrides_in_force`: `src/app/integration/check_overrides_tests.rs::check_reports_user_overrides_in_force` (`trusted`, `records only`, `config only`)
- No applied settings gives no text lines and an empty `overrides_in_force`: `src/app/integration/check_overrides_tests.rs::check_reports_user_overrides_in_force` (`inside repository`, `relative home`, `false`, `no config`, `no home`)
- Every setting set to true in the rule file's `[refusal_overrides]` is listed in `overrides_in_force`, in setting name order, with `file` the rule file path as cctao found it: `src/app/integration/check_overrides_tests.rs::check_reports_user_overrides_in_force` (`one rule setting`, `all rule settings`)
- Rule file settings and trusted user config settings are listed together, sorted by setting then file: `src/app/integration/check_overrides_tests.rs::check_reports_user_overrides_in_force` (`rule and trusted config`)
- Rule file settings are listed without a home and when the user config is not trusted, and the user config's settings are then left out: `src/app/integration/check_overrides_tests.rs::check_reports_user_overrides_in_force` (`rule without home`, `rule with untrusted config`)

## check_home
- An unset home gives none and writes nothing: `src/app/check_home_tests.rs::check_home_classifies_and_reports_home` (`unset`)
- An absolute home gives its path and writes nothing: `src/app/check_home_tests.rs::check_home_classifies_and_reports_home` (`absolute`)
- A home that is not absolute gives none and writes `cctao: <VAR> is not absolute (<value>), so nothing is kept for this run` once: `src/app/check_home_tests.rs::check_home_classifies_and_reports_home` (`relative`)
- Controls in the value are escaped in that line: `src/app/check_home_tests.rs::check_home_classifies_and_reports_home` (`control`)

## check_json
- No base omits base and retains null base_mode: `src/output/check_json_tests.rs::without_a_base_required_fields_are_present_and_base_is_absent`
- Keep serialized report keys without internal record: `src/output/check_json_tests.rs::without_a_base_required_fields_are_present_and_base_is_absent`
- Base serialized in hex: `src/output/check_json_tests.rs::with_a_base_required_fields_include_its_hex_text`
- Add supplied exit and next at top level: `src/output/check_json_tests.rs::exit_and_next_carry_the_values_given`
- Keep finding rule, location and fix: `src/output/check_json_tests.rs::a_findings_fields_come_through`
- Comparison mode preserved: `src/output/check_json_tests.rs::with_a_base_required_fields_include_its_hex_text` (`compare`)
- Added-lines mode preserved: `src/output/check_json_tests.rs::with_a_base_required_fields_include_its_hex_text` (`added_lines`)
- Report serializes to a JSON value across all variants, optional fields, collections and custom serializers: `src/output/check_json_tests.rs::every_report_variant_serializes_to_a_value`
- ESC, NUL and CR in finding rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in finding rule`, `nul in finding rule`, `cr in finding rule`)
- ESC, NUL and CR in finding path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in finding path`, `nul in finding path`, `cr in finding path`)
- ESC, NUL and CR in finding what are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in finding what`, `nul in finding what`, `cr in finding what`)
- ESC, NUL and CR in finding fix are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in finding fix`, `nul in finding fix`, `cr in finding fix`)
- ESC, NUL and CR in finding owner are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in finding owner`, `nul in finding owner`, `cr in finding owner`)
- ESC, NUL and CR in finding library are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in finding library`, `nul in finding library`, `cr in finding library`)
- ESC, NUL and CR in finding sample are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in finding sample`, `nul in finding sample`, `cr in finding sample`)
- ESC, NUL and CR in failed rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in failed rule`, `nul in failed rule`, `cr in failed rule`)
- ESC, NUL and CR in failed stderr_tail are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in failed stderr_tail`, `nul in failed stderr_tail`, `cr in failed stderr_tail`)
- ESC, NUL and CR in exception rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in exception rule`, `nul in exception rule`, `cr in exception rule`)
- ESC, NUL and CR in exception path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in exception path`, `nul in exception path`, `cr in exception path`)
- ESC, NUL and CR in exception what are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in exception what`, `nul in exception what`, `cr in exception what`)
- ESC, NUL and CR in exception reason are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in exception reason`, `nul in exception reason`, `cr in exception reason`)
- ESC, NUL and CR in exception approved are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in exception approved`, `nul in exception approved`, `cr in exception approved`)
- ESC, NUL and CR in not_available rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in not_available rule`, `nul in not_available rule`, `cr in not_available rule`)
- ESC, NUL and CR in not_available why are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in not_available why`, `nul in not_available why`, `cr in not_available why`)
- ESC, NUL and CR in skipped rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in skipped rule`, `nul in skipped rule`, `cr in skipped rule`)
- ESC, NUL and CR in skipped path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in skipped path`, `nul in skipped path`, `cr in skipped path`)
- ESC, NUL and CR in skipped why are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in skipped why`, `nul in skipped why`, `cr in skipped why`)
- ESC, NUL and CR in covers_nothing rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in covers_nothing rule`, `nul in covers_nothing rule`, `cr in covers_nothing rule`)
- ESC, NUL and CR in not_applicable rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in not_applicable rule`, `nul in not_applicable rule`, `cr in not_applicable rule`)
- ESC, NUL and CR in not_applicable why are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in not_applicable why`, `nul in not_applicable why`, `cr in not_applicable why`)
- ESC, NUL and CR in expired rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in expired rule`, `nul in expired rule`, `cr in expired rule`)
- ESC, NUL and CR in expired path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in expired path`, `nul in expired path`, `cr in expired path`)
- ESC, NUL and CR in expired what are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in expired what`, `nul in expired what`, `cr in expired what`)
- ESC, NUL and CR in expired reason are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in expired reason`, `nul in expired reason`, `cr in expired reason`)
- ESC, NUL and CR in expired approved are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in expired approved`, `nul in expired approved`, `cr in expired approved`)
- ESC, NUL and CR in unverified rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in unverified rule`, `nul in unverified rule`, `cr in unverified rule`)
- ESC, NUL and CR in unverified path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in unverified path`, `nul in unverified path`, `cr in unverified path`)
- ESC, NUL and CR in unverified what are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in unverified what`, `nul in unverified what`, `cr in unverified what`)
- ESC, NUL and CR in unverified reason are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in unverified reason`, `nul in unverified reason`, `cr in unverified reason`)
- ESC, NUL and CR in unverified approved are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in unverified approved`, `nul in unverified approved`, `cr in unverified approved`)
- ESC, NUL and CR in unverified why are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in unverified why`, `nul in unverified why`, `cr in unverified why`)
- ESC, NUL and CR in silenced_by_rule rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in silenced_by_rule rule`, `nul in silenced_by_rule rule`, `cr in silenced_by_rule rule`)
- ESC, NUL and CR in settings_silenced file are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in settings_silenced file`, `nul in settings_silenced file`, `cr in settings_silenced file`)
- ESC, NUL and CR in settings_silenced setting are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in settings_silenced setting`, `nul in settings_silenced setting`, `cr in settings_silenced setting`)
- ESC, NUL and CR in settings_silenced entry are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in settings_silenced entry`, `nul in settings_silenced entry`, `cr in settings_silenced entry`)
- ESC, NUL and CR in settings_silenced rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in settings_silenced rule`, `nul in settings_silenced rule`, `cr in settings_silenced rule`)
- ESC, NUL and CR in engines version are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in engines version`, `nul in engines version`, `cr in engines version`)
- ESC, NUL and CR in silenced finding rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in silenced finding rule`, `nul in silenced finding rule`, `cr in silenced finding rule`)
- ESC, NUL and CR in silenced finding path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in silenced finding path`, `nul in silenced finding path`, `cr in silenced finding path`)
- ESC, NUL and CR in silenced finding what are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in silenced finding what`, `nul in silenced finding what`, `cr in silenced finding what`)
- ESC, NUL and CR in silenced finding fix are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in silenced finding fix`, `nul in silenced finding fix`, `cr in silenced finding fix`)
- ESC, NUL and CR in silenced finding owner are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in silenced finding owner`, `nul in silenced finding owner`, `cr in silenced finding owner`)
- ESC, NUL and CR in silenced finding library are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in silenced finding library`, `nul in silenced finding library`, `cr in silenced finding library`)
- ESC, NUL and CR in silenced finding sample are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in silenced finding sample`, `nul in silenced finding sample`, `cr in silenced finding sample`)
- ESC, NUL and CR in next are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/check_json_tests.rs::outside_strings_escape_control_characters` (`esc in next`, `nul in next`, `cr in next`)

## check_report
- Run selected ids and deliver base findings: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`compare: the rules with findings run on the base, their findings reach the compared report`)
- Empty selection skips execution but compares: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`compare with no rule to run on the base: no base run`)
- Comparison carries failed outcome and flag: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`compare where the base run failed: the rule is Failed on the base`)
- Added-line mode passes base to plain builder: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`added lines: the report gets the base, nothing runs on it`)
- No base uses plain builder: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`no base: the report gets none`)
- Forward approvals and no-files and attach ordered skipped entries: `src/app/check_report_tests.rs::check_report_compares_against_the_base_unless_added_lines_or_no_base` (`no base: the report gets none`)
- Plain builder errors propagate: `src/app/run_check_tests.rs::a_report_that_cannot_be_built_is_a_usage_error`
- Compared builder errors propagate: `src/app/integration/check_report_tests.rs::conditions_compared_error` (`outside`)
- The base run writes to the err given, so the base-copy guard's cannot-remove line reaches stderr escaped: `src/app/integration/check_world_real_tests.rs::base_copy_cleanup_error_reaches_escaped_stderr`

## check_restore
- Refuse missing backup reference: `src/app/check_restore_tests.rs::check_restore_rows` (`no .old recorded`)
- Refuse absent backup: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, .old gone`)
- Refuse occupied destination: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, settings path back`)
- Block higher priority file: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, higher precedence .ruff.toml`)
- Allow lower priority file: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, lower precedence ruff.toml left`)
- Local conflict wins: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, same-folder .ruff.toml wins over a file between`)
- First intervening file blocks: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, settings files between the rule file and the settings file`)
- Allow clear ancestor restore: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, nothing between`)
- Allow unobstructed rename: `src/app/check_restore_tests.rs::check_restore_rows` (`rename, another settings file left`)
- Hidden settings block cut restore: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, higher precedence .ruff.toml`)
- Plain settings block cut restore: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, higher precedence ruff.toml`)
- Report first conflict: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, both higher precedence files`)
- Type refusal before rank: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, link before higher precedence file`)
- Allow clean project: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, clean`)
- Unparseable text has no confirmed table: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, text that does not parse`)
- Block existing table: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, [tool.ruff] back`)
- Block missing project: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, pyproject gone`)
- Block link: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, pyproject a link`)
- Carry read failure and repair action: `src/app/check_restore_tests.rs::check_restore_rows` (`cut, pyproject unreadable`)

## check_state_folders
- Missing .local ends the initial walk but its descendants still get rechecked: `src/app/integration/state_swap_install_tests.rs::conditions_state_changes_immediately_after_directory_creation`
- Existing folders permit reading the record: `tests/install/uninstall.rs::uninstall_removes_recorded_legacy_cursor_skill`
- A file at state stops install: `tests/install/state_folders.rs::install_state_file`
- A file at state stops uninstall: `tests/install/state_folders.rs::uninstall_state_file`
- Refuse a link at .local: `tests/install/state_folders.rs::install_local_link` (cfg(unix))
- Refuse a link at state even without a record: `tests/install/state_folders.rs::uninstall_state_link_without_record` (cfg(unix))
- Refuse a link at cctao: `tests/install/state_folders.rs::uninstall_cctao_link` (cfg(unix))
- Refuse a state junction before placement: `tests/install/state_folders.rs::install_state_junction` (cfg(windows))
- Refuse a state junction before removal: `tests/install/state_folders.rs::uninstall_state_junction` (cfg(windows))
- Return PermissionDenied from the first folder inspection: `src/install/disk/check_state_folders_tests.rs::check_state_folders_returns_the_first_look_error`

## CheckWorld::real
- The real world's now is the report ports' clock: `src/app/integration/check_world_real_tests.rs::real_world_uses_report_ports_clock`
- One ReportPorts reaches both report builds: `src/app/integration/check_world_real_tests.rs::both_report_builds_read_the_one_report_ports_clock`
- Only regular files exist for discovery: `tests/world/check_world_real.rs::exists_is_true_for_a_file_only`
- Read rules from disk: `tests/world/check_world_real.rs::read_reads_a_rule_file_from_disk`
- Missing repository errors propagate: `tests/world/check_world_real.rs::toplevel_and_rev_parse_of_a_missing_folder_are_errors`
- The repository root and a named revision resolve on success: `src/app/integration/check_world_real_tests.rs::real_world_resolves_repository_and_revision`
- Empty rules produce no runs: `tests/world/check_world_real.rs::run_rules_of_a_rule_file_with_no_rules_is_empty`
- Count active exceptions: `tests/world/check_world_real.rs::build_report_with_no_base_counts_the_exception_in_force`
- Verify using actual history: `tests/world/approvals_real.rs::author_other_is_unverified`
- Merge project rules and account for silencers: `tests/world/ruff_settings_merge_real.rs::project_merge_matches_ruff_and_reports_project_only_codes_and_silenced_ignore`
- Detect unread settings: `tests/world/ruff_settings_merge_real.rs::deeper_settings_produce_one_warning_without_changing_findings_or_exit`
- The telemetry file under the home folder records time in YYYY-MM-DDTHH:MM:SSZ form: `tests/world/telemetry_real.rs::merged_history_records_first_parent_root_and_fields`
- An empty environment key returns None: `src/app/integration/check_world_real_tests.rs::conditions_absent_variable`
- Non-UTF-8 value decoded lossily: `src/app/env_text_tests.rs::env_text_reads_the_value_lossily`
- The base run forwards its err to the engines, so the base-copy guard's cannot-remove line reaches the escaped stderr: `src/app/integration/check_world_real_tests.rs::base_copy_cleanup_error_reaches_escaped_stderr`

## choose_targets
- Explicit targets override -y and the picker, retaining first occurrences in requested order: `src/install/plan/choose_targets_tests.rs::targets_keep_the_detected_ones_in_order_deduped` (`detected in order`)
- Skip an undetected target and name its missing folder while retaining detected targets: `src/install/plan/choose_targets_tests.rs::an_undetected_target_is_noted_by_name_and_not_wired` (`one missing`)
- No detections list the folders searched without prompting: `src/install/plan/choose_targets_tests.rs::nothing_detected_names_the_folders_looked_for_and_asks_no_one`
- With -y select all detections without prompting: `src/install/plan/choose_targets_tests.rs::yes_wires_every_detected_harness`
- Ask once at a terminal and use the selection: `src/install/plan/choose_targets_tests.rs::at_a_terminal_the_picker_gets_the_detected_list_and_its_answer_is_used`
- Return the picker's error: `src/install/plan/choose_targets_tests.rs::at_a_terminal_the_picker_gets_the_detected_list_and_its_answer_is_used`
- Without a terminal or flags select none and give the --target command: `src/install/plan/choose_targets_tests.rs::no_terminal_and_no_yes_wires_nothing_and_says_how`
- Explicit empty targets select nothing, produce no notes and bypass the interactive picker: `src/install/plan/choose_targets_tests.rs::targets_keep_the_detected_ones_in_order_deduped` (`empty interactive targets`)
- Repeated undetected Codex targets produce exactly one missing-folder note and wire nothing: `src/install/plan/choose_targets_tests.rs::an_undetected_target_is_noted_by_name_and_not_wired` (`repeated missing Codex`)

## command_help
- `check` returns only usage line 1 after the heading, newline terminated: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`check`)
- `rules` returns only usage lines 2 and 3 after the heading, newline terminated: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`rules`)
- `baseline` returns only usage line 4 after the heading, newline terminated: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`baseline`)
- `install` returns usage line 5, an empty line, then `The state folder serves one user, running one install or uninstall at a time.`, newline terminated: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`install`)
- `uninstall` returns usage line 6, an empty line, then the same state-folder sentence, newline terminated: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`uninstall`)
- The state-folder sentence is a whole line of USAGE, so the general help and the install and uninstall help say the same: `src/args/usage_tests.rs::the_state_folder_note_is_a_whole_line`
- `state` returns only usage lines 7 and 8 after the heading, newline terminated: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`state`)
- `stats` returns only usage line 9 after the heading, newline terminated: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`stats`)
- `import` returns only usage line 10 after the heading, newline terminated: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`import`)
- `help` returns only usage line 11 after the heading, newline terminated: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`help`)
- `--version` returns only usage line 12 after the heading, newline terminated: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`--version`)
- An unknown command returns empty text: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`frobnicate`)
- A partial command such as stat matches neither stats nor state: `src/args/command_help_tests.rs::each_command_gets_its_usage_lines` (`stat`)

## config_path
- Config lives at `.config/cctao/config.toml` under home: `src/home_files/config_path_tests.rs::config_path_is_dot_config_cctao_config_toml_under_home` (`/h`)
- Spaces in home are preserved: `src/home_files/config_path_tests.rs::config_path_is_dot_config_cctao_config_toml_under_home` (`/Users/a b`)

## config_trust
- A config inside any repository being checked, even through a link, is untrusted and the reason names that repository: `src/app/config_trust_tests.rs::config_trust` (`inside`, `linked inside`, `second`)
- If the config or repository cannot be located, the config is untrusted and the reason says why its location cannot be determined: `src/app/config_trust_tests.rs::config_trust` (`missing config`, `missing repository`)
- A config outside the repository or with no repository to check gives no reason for refusal: `src/app/config_trust_tests.rs::config_trust` (`outside`, `no repositories`, `missing config without repositories`)

## cut_pyproject_facts
- Refusal prevents read: `src/app/cut_pyproject_facts_tests.rs::cut_pyproject_facts_rows` (`refused link`)
- Pass through text: `src/app/cut_pyproject_facts_tests.rs::cut_pyproject_facts_rows` (`read text`)
- Pass through absence: `src/app/cut_pyproject_facts_tests.rs::cut_pyproject_facts_rows` (`missing`)
- Pass through error: `src/app/cut_pyproject_facts_tests.rs::cut_pyproject_facts_rows` (`read error`)

## cut_ruff_tables
- Cut the whole file at byte zero with no preceding table: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`ruff only`)
- Keep intervening tables and record separate pieces with original offsets and preceding headers: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`non-contiguous`)
- Group consecutive Ruff tables with their intervening comment: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`adjacent ruff tables are one piece`)
- Leave the next header’s comment in place but cut the comment separated from it by a blank line: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`comment attached to the next header`)
- Preserve CRLF on both sides of the cut and count it in the offset: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`crlf`)
- Keep nested array items inside the cut: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`multi-line array line starting [`)
- Keep leading keys and cut a quoted header without a predecessor or final newline: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`top-level keys before it`)
- Return no cut for unrelated settings: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`no ruff`)
- Refuse dotted Ruff keys under [tool]: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`dotted under [tool]`)
- Refuse top-level dotted Ruff keys: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`dotted at the top`)
- Refuse an inline Ruff table under [tool]: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`inline under [tool]`)
- Refuse a cut that leaves dotted Ruff settings behind: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`table and dotted keys`)
- Refuse invalid input TOML: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_parse_errors_name_the_text_and_byte` (`does not parse`)
- Accept repeated array headers and a separate Ruff subtable for exact restoration: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_then_exact_put_back_round_trips` (`[[tool.ruff.x]]`)
- Round-trip a commented header and non-ASCII value: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_then_exact_put_back_round_trips` (`[ tool . "ruff" ] # settings`)
- Refuse a cut that leaves an unterminated multiline string and identify the parse error in the remaining text: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_parse_errors_name_the_text_and_byte` (`a line inside a string taken for a header leaves an unterminated string`)
- Refuse a cut that changes a multiline string in another setting: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`a cut out of a string changes other settings`)
- Refuse cut tables that do not parse independently and identify the parse error in the cut text: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_parse_errors_name_the_text_and_byte` (`the cut tables do not parse on their own`)
- Refuse cut tables that parse but contain different Ruff settings: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`the cut tables hold other ruff settings`)
- Accept a NaN in the cut Ruff settings: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`a nan in [tool.ruff] is accepted`)
- Accept a NaN in the retained project settings: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_ruff_tables_rows` (`a nan in [project] is accepted`)

## CutPiece::from_json
- Read the offset, table bytes and preceding header: `src/ruff_import/pyproject/cut_piece_from_json_tests.rs::from_json_rows` (`offset: 7, after: "[a]"`)
- Read a piece at byte zero with no preceding header: `src/ruff_import/pyproject/cut_piece_from_json_tests.rs::from_json_rows` (`offset: 0, after: null`)
- Reject an absent after field rather than treating it as null: `src/ruff_import/pyproject/cut_piece_from_json_tests.rs::from_json_rows` (`json!({"offset": 0, "bytes": "[tool.ruff]\n"})`)
- Reject a negative offset: `src/ruff_import/pyproject/cut_piece_from_json_tests.rs::from_json_rows` (`offset: -1`)
- Reject non-string bytes: `src/ruff_import/pyproject/cut_piece_from_json_tests.rs::from_json_rows` (`bytes: 3`)
- Reject a preceding header that is neither a string nor null: `src/ruff_import/pyproject/cut_piece_from_json_tests.rs::from_json_rows` (`after: 1`)
- Reject a string in place of an object: `src/ruff_import/pyproject/cut_piece_from_json_tests.rs::from_json_rows` (`"[tool.ruff]"`)
- Reject a piece with no offset field: `src/ruff_import/pyproject/cut_piece_from_json_tests.rs::from_json_rows` (`{"bytes": "[tool.ruff]\n", "after": null}`)
- Reject a piece with no bytes field: `src/ruff_import/pyproject/cut_piece_from_json_tests.rs::from_json_rows` (`{"offset": 0, "after": null}`)

## CutPiece::to_json
- Write the byte offset, CRLF text and preceding header as JSON fields: `src/ruff_import/pyproject/cut_piece_to_json_tests.rs::to_json_rows` (`offset: 22, after: "[project]"`)
- Write zero offset and explicit null for a missing predecessor: `src/ruff_import/pyproject/cut_piece_to_json_tests.rs::to_json_rows` (`offset: 0, after: null`)

## detect_harnesses
- Offer Claude then Grok when their home folders exist and Codex is absent: `tests/install/harnesses.rs::interactive_picker_receives_detected_harnesses_and_wires_only_selection`
- Detect the home harness even for a project-local install: `tests/install/harnesses.rs::local_wires_project_instead_of_home`
- an undetected harness is not wired even when named: `tests/install/harnesses.rs::undetected_explicit_target_is_not_wired_and_is_noted`
- without --yes or --target nothing is wired: `tests/install/harnesses.rs::noninteractive_without_yes_or_targets_wires_nothing_and_explains_how`
- A regular file named .claude is not a detected harness; -y leaves the file untouched and reports no harness found: `tests/install/harnesses.rs::a_regular_file_is_not_a_detected_harness`

## discover_rule_file
- Resolve relative flag without probes: `src/app/discover_rule_file_tests.rs::the_flag_is_joined_to_cwd_without_asking_git_or_the_disk`
- Absolute flag unchanged: `src/app/discover_rule_file_tests.rs::an_absolute_flag_is_taken_as_given`
- Use top-level tao.toml: `src/app/discover_rule_file_tests.rs::the_file_at_the_repository_top_when_it_exists`
- Reject missing tao.toml even with legacy file: `src/app/discover_rule_file_tests.rs::no_tao_file_at_the_repository_top_though_temperare_toml_is_there`
- Not a working copy names current directory: `src/app/discover_rule_file_tests.rs::outside_a_repository_names_cwd`
- Other failures quote git cause: `src/app/discover_rule_file_tests.rs::any_other_git_error_is_quoted`

## ensure_folder
- Missing entry becomes a directory: `src/home_files/integration/ensure_folder_tests.rs::ensure_folder_makes_or_accepts_folders_and_refuses_files` (`missing`)
- Existing directory succeeds: `src/home_files/integration/ensure_folder_tests.rs::ensure_folder_makes_or_accepts_folders_and_refuses_files` (`folder`)
- Existing file is named in the refusal and left intact: `src/home_files/integration/ensure_folder_tests.rs::ensure_folder_makes_or_accepts_folders_and_refuses_files` (`file`)
- Linked folder is named instead of the config file and nothing is written through it: `src/app/integration/state_switch_tests.rs::state_switch_names_a_linked_folder_without_writing_through_it` (`.config/cctao`) (cfg(unix))
- Junction blocks writes into its target: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_does_not_follow_state_folder_link`
- Missing parent returns NotFound without creating the parent: `src/home_files/integration/ensure_folder_tests.rs::ensure_folder_returns_not_found_when_parent_is_missing`
- File parent returns the NotADirectory metadata error and stays unchanged: `src/home_files/integration/ensure_folder_tests.rs::ensure_folder_returns_metadata_error_for_a_file_parent` (cfg(unix))
- A link or reparse point refusal ends ` (override: config_through_link)` when the setting is given: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_config_folder_refused`, `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_cctao_folder_refused`

## env_text
- An absent variable stays absent: `src/app/env_text_tests.rs::env_text_reads_the_value_lossily` (`None`)
- Valid text is unchanged: `src/app/env_text_tests.rs::env_text_reads_the_value_lossily` (`abc`)
- An empty but present variable stays present as empty text: `src/app/env_text_tests.rs::env_text_reads_the_value_lossily` (`""`)
- An invalid byte between a and b becomes U+FFFD: `src/app/env_text_tests.rs::env_text_reads_the_value_lossily` (`0xff`) (cfg(unix))

## env_vars_of
- Every name in `engines::READ_NAMES` is kept: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`READ_NAMES: <name>`)
- `CARGO_HOME` is kept: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`cargo home`)
- `HOME` is kept: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`home`)
- `USERPROFILE` is kept: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`user profile`)
- A name starting with `HADOLINT_` is kept: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`hadolint prefix`)
- `PATH` is kept: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`path`)
- `PATHEXT` is kept: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`pathext`)
- `CCTAO_SESSION` is kept: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`cctao session`)
- `CODETEAM_SESSION` is kept: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`codeteam session`)
- `CCTAO_TOKENS_SAVED` is kept: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`tokens saved`)
- An unlisted name is dropped: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`unlisted`)
- `HADOLINT` without the underscore is dropped: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`prefix without underscore`)
- `HADOLINT_` inside a name does not match: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`prefix not at start`)
- `PATH` does not match `PATHX`: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`name is not prefix`)
- `Path` is kept with its original spelling: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`mixed case path windows`) (cfg(windows))
- `Path` is dropped: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`mixed case path other`) (cfg(not(windows)))
- `hadolint_x` is kept with its original spelling: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`mixed case prefix windows`) (cfg(windows))
- `hadolint_x` is dropped: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`mixed case prefix other`) (cfg(not(windows)))
- Kept pairs retain input order, duplicate names and unchanged values: `src/app/env_vars_of_tests.rs::env_vars_of_keeps_only_the_listed_names` (`order and unchanged values`)

## escape_controls
- C0 controls other than tab and LF use lowercase hex without leading zeros: `src/app/escape_controls_tests.rs::control_escape_rows` (`nul`, `backspace`, `vertical tab`, `unit separator`)
- Tab and LF stay unchanged: `src/app/escape_controls_tests.rs::control_escape_rows` (`tab`, `line feed`)
- DEL and C1 use `\u{7f}` through `\u{9f}`: `src/app/escape_controls_tests.rs::control_escape_rows` (`del`, `c1 first`, `c1 last`)
- Tilde (U+007E) and nonbreaking space (U+00A0) stay unchanged: `src/app/escape_controls_tests.rs::control_escape_rows` (`tilde`, `nonbreaking space`)
- Other Unicode text stays unchanged: `src/app/escape_controls_tests.rs::control_escape_rows` (`unicode text`)
- ESC, carriage return, bell and CSI become `\u{1b}`, `\u{d}`, `\u{7}` and `\u{9b}` even among other characters: `src/app/escape_controls_tests.rs::control_escape_rows` (`escape`, `carriage return`, `bell`, `csi`, `mixed`)

## EscapedWriter::flush
- Flushing after a write leaves the written bytes unchanged: `src/app/escaped_writer_write_tests.rs::control_escape_writer_rows` (`flush`)

## EscapedWriter::write
- The returned count is the input byte count, not the longer escaped count: `src/app/escaped_writer_write_tests.rs::control_escape_writer_rows` (`write length`)

## EscapedWriter::write_all
- ESC is written as `\u{1b}`: `src/app/escaped_writer_write_tests.rs::control_escape_writer_rows` (`escape`)
- CSI is written as `\u{9b}`: `src/app/escaped_writer_write_tests.rs::control_escape_writer_rows` (`csi`)
- An invalid UTF-8 byte is written as U+FFFD: `src/app/escaped_writer_write_tests.rs::control_escape_writer_rows` (`invalid`)
- The inner writer's error is returned: `src/app/escaped_writer_write_tests.rs::control_escape_writer_returns_inner_error`

## exception_pick
- Empty history not committed: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`no steps`)
- Match whole exception: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`only another reason committed`)
- Absent in parent means added: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`added by the only step`)
- Carry-forward is not addition: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`added, then carried`)
- Last exact addition wins: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`remade from another reason: the newest`)
- Merge-only addition marked merge: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`added in a merge`)
- Held without maker marked merge: `src/app/exception_pick_tests.rs::exception_pick_finds_the_newest_plain_commit_that_added_it` (`held, its parent holding it too`)

## exception_verdict
- Author verifies without signature: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`made by the approver`)
- Report mismatch: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`made by another author`)
- Merge reason without verification: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`made in a merge`)
- Malformed approval rejected: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`approved names no email`)
- Verify signer on introducing commit: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`signed by the approver`)
- Unsigned commit refused: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`unsigned`)
- Uncommitted skips signature: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`not committed asks no signature`)
- Propagate signature error: `src/app/exception_verdict_tests.rs::exception_verdict_picks_the_commit_that_made_it_and_judges_its_approver` (`the signature cannot be read`)

## exit_code
- Quality error exits 1: `src/output/exit_code_tests.rs::a_quality_error_alone_is_1`
- Failure exits 5: `src/output/exit_code_tests.rs::a_failed_engine_alone_is_5`
- Unavailable exits 3: `src/output/exit_code_tests.rs::a_not_available_rule_alone_is_3`
- Security error exits 4: `src/output/exit_code_tests.rs::a_security_error_alone_is_4`
- Empty exits 0: `src/output/exit_code_tests.rs::an_empty_report_is_0`
- Quality beats failure: `src/output/exit_code_tests.rs::a_quality_error_outranks_a_failed_engine`
- Failure beats unavailable: `src/output/exit_code_tests.rs::a_failed_engine_outranks_a_not_available_rule`
- Unavailable beats security: `src/output/exit_code_tests.rs::a_not_available_rule_outranks_a_security_error`
- Quality warning does not mask security error: `src/output/exit_code_tests.rs::a_security_error_with_a_quality_warning_is_4`
- Security warning exits 0: `src/output/exit_code_tests.rs::a_security_warning_alone_is_0`
- Quality warning exits 0: `src/output/exit_code_tests.rs::a_quality_warning_alone_is_0`
- Uncovered paths rank below all errors: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4`
- Quality watch ignores stale error count: `src/output/exit_code_tests.rs::an_empty_report_is_0` (`watch Quality with stale counts`)
- Security watch ignores stale error count: `src/output/exit_code_tests.rs::an_empty_report_is_0` (`watch Security with stale counts`)
- Uncovered alone exits 6: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`covers nothing alone`)
- Quality beats uncovered: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`quality error`)
- Failure beats uncovered: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`failed engine`)
- Unavailable beats uncovered: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`not available rule`)
- Security beats uncovered: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`security error`)
- Warnings leave uncovered at 6: `src/output/exit_code_tests.rs::covers_nothing_is_6_below_1_5_3_and_4` (`only warnings`)

## failed_tails
- No failures yield empty text: `src/output/failed_tails_tests.rs::no_failed_rule_is_the_empty_string`
- Use engine name, indent every line and terminate last line: `src/output/failed_tails_tests.rs::a_two_line_tail_is_a_head_line_then_each_line_indented`
- Mark empty tail on header: `src/output/failed_tails_tests.rs::an_empty_tail_says_empty_on_the_head_line`
- Preserve report order across mixed tails: `src/output/failed_tails_tests.rs::two_failed_rules_come_in_report_order`

## file_bytes_at_pick
- No parent skips lookup and differing bytes are held: `src/app/file_bytes_at_pick_tests.rs::reads_step_parent_and_base` (`root`)
- Equal parent bytes do not introduce change: `src/app/file_bytes_at_pick_tests.rs::reads_step_parent_and_base` (`parent unchanged`)
- Step lookup failure propagates: `src/app/file_bytes_at_pick_tests.rs::reads_step_parent_and_base` (`step error`)
- Parent failure propagates: `src/app/file_bytes_at_pick_tests.rs::reads_step_parent_and_base` (`parent error`)
- Base failure propagates: `src/app/file_bytes_at_pick_tests.rs::reads_step_parent_and_base` (`base error`)
- Changed bytes identify introducing step: `tests/world/approvals_real.rs::edited_ast_grep_file_names_its_commit`

## file_bytes_loosenings
- An absolute config inside the repository is read by its relative path and reported by its absolute path: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`absolute config inside`)
- An unchanged absolute config inside the repository is read by its relative path on both sides and reports no loosening: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`absolute config inside unchanged`)
- Report changed external check: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`own YAML edited`)
- Skip identical bytes: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`own YAML unchanged`)
- Report deletion: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`own YAML gone now`)
- Report new file: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`own YAML new now`)
- Ignore absent pair: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`own YAML missing on both sides`)
- Skip renamed check: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`check moved to another file`)
- Skip embedded check: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`a set's YAML`)
- Skip newly embedded check: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`now embedded`)
- Other engines do not name YAML: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`not ast-grep`)
- Report altered same-path config: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`config edited`)
- Skip unchanged config: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`config unchanged`)
- Skip removed reference: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`config only at the base`)
- Skip changed reference: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`config moved`)
- Check precedes config: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`both files edited: check then config`)
- Ignore removed rule: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`rule gone now`)
- Preserve base order: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`in the base's order`)
- Name rule and path on blob failure: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`git cannot read the base`)
- Absolute resolution failure is usage error: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`top error`)
- Read relative and report original: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`absolute check inside`)
- Reject external file: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`absolute check outside`)
- Reject drive-relative C:x as outside the repository: `src/app/file_bytes_loosenings_tests.rs::file_bytes_loosenings_finds_each_named_file_whose_bytes_changed` (`C:x`) (cfg(windows))

## file_bytes_pick
- Empty history has no commit: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`no steps`)
- Changed bytes identify maker: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`changed by the only step`)
- Unchanged descendant not maker: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`changed, then carried`)
- Last maker wins: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`changed twice: the newest`)
- Deletion counts: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`deleted by the only step`)
- Parentless difference only held: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`a step with no parent`)
- Merge not plain maker: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`changed in a merge`)
- Unchanged from base not committed: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`untouched by every step`)
- Reversion counts: `src/app/file_bytes_pick_tests.rs::file_bytes_pick_finds_the_newest_plain_commit_that_changed_the_file` (`changed and changed back: the newest change`)

## file_error_io
- A missing path gives NotFound and `x: no such file or folder`: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`NotFound`)
- An existing path gives AlreadyExists and `x: already exists`: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`Exists`)
- A non-file gives Other and `x: not a regular file`: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`NotAFile`)
- A Changed error names the destination and says it changed while being opened: `src/write_through_temp_tests.rs::write_through_temp_replaces_only_after_a_complete_write` (`write`)
- Changed maps to Other with the path: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`Changed`)
- Link maps to Other with the path: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`Link`)
- Outside maps to Other with the path: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`Outside`)
- HardLinked maps to Other with the path: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`HardLinked`)
- FolderUnreadable maps to Other with the path and the folder: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`FolderUnreadable`)
- Other maps to Other and keeps its message after the path: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`Other`)
- NotText maps to Other with the path: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`NotText`)
- NotAFolder maps to Other with the path: `src/file_error_io_tests.rs::file_error_io_names_the_path_and_maps_the_kind` (`NotAFolder`)

## file_error_why
- NotFound gives `is not there`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`NotFound`)
- NotText gives `is not text`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`NotText`)
- NotAFile gives `is not a file`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`NotAFile`)
- NotAFolder gives `is not a folder`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`NotAFolder`)
- Link gives `is a symbolic link`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`Link`)
- Outside gives `is outside the folder`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`Outside`)
- Exists gives `already exists`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`Exists`)
- Changed gives `changed while read`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`Changed`)
- HardLinked gives `is hard linked`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`HardLinked`)
- FolderUnreadable gives `cannot read /h/x`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`FolderUnreadable`)
- Other gives `Permission denied (os error 13)`: `src/app/file_error_why_tests.rs::file_error_why_rows` (`Other`)

## find_ruff_settings
- Do not search outside repository: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`a folder outside the top finds nothing`)
- Absent candidates give none: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`empty tree`)
- Ignore scalar tool.ruff: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`non-table ruff`)
- Parse local standalone settings: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`ruff.toml in the folder`)
- Extract table and retain original text: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`pyproject.toml with tool.ruff gives its tool.ruff table`)
- Track ancestor distance: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`two folders up`)
- Name all additional candidates in order: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`two folders up, with ruff.toml and pyproject.toml's tool.ruff beside .ruff.toml`)
- Unrelated project does not conflict: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`a pyproject.toml without tool.ruff beside ruff.toml is not a settings file`)
- Reject invalid bytes: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`ruff.toml not UTF-8`)
- Report first syntax error line: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`ruff.toml not TOML`)
- Invalid project blocks ascent: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`pyproject.toml not TOML stops the search`)
- First unreadable candidate names cause: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`unreadable .ruff.toml before readable ruff.toml`)
- Uncertain project blocks ascent: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`unreadable deeper pyproject before top settings`)
- Unreadable later file conflicts: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`unreadable later ruff.toml beside found .ruff.toml`)
- Unreadable later project conflicts: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`unreadable later pyproject.toml beside found ruff.toml`)
- Unreadable ancestor conflicts: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`unreadable settings above found folder`)
- Malformed later project conflicts: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`invalid pyproject beside found ruff.toml`)
- Malformed later standalone conflicts: `src/app/find_ruff_settings_tests.rs::find_ruff_settings_reads_the_settings_file_the_search_finds` (`invalid ruff.toml beside found .ruff.toml`)

## find_table
- Find the rule by id and leave the following rule untouched: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`own rule with no params: lines after its last key`)
- Find an override by its rule key after the baseline declaration: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a set's rule with an override`)
- Return no match when the file contains only the baseline: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a set's rule with no override gets one`)
- Skip a rule with another id and apply the gain only to the matching second rule: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`only the second rule matches`)

## first_parent_root
- Root is HEAD: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 0, only HEAD`)
- Immediate parent root: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 1`)
- Two generations: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 2`)
- Between doubling probes: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 3`)
- Exact doubling boundary: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 8, a power of two`)
- Beyond doubling boundary: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 9, one past it`)
- Deep history in 17 probes: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth 221, a line of 222 commits`)
- Absent HEAD returns none: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`HEAD names no commit`)
- HEAD failure aborts: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`HEAD read error`)
- Expansion failure aborts: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`git fails at HEAD~4`)
- Bisection failure aborts: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`bisect read error`)
- Doubling overflow aborts: `src/app/first_parent_root_tests.rs::first_parent_root_finds_the_last_revision_that_resolves` (`depth overflow`)

## first_refused_folder
- Check every folder outermost first with no refusal: `src/install/plan/first_refused_folder_tests.rs::first_refused_folder_walks_the_state_folders_outermost_first` (`all fine`)
- Stop at a link in the first position: `src/install/plan/first_refused_folder_tests.rs::first_refused_folder_walks_the_state_folders_outermost_first` (`.local a link`)
- Stop at a link in the middle: `src/install/plan/first_refused_folder_tests.rs::first_refused_folder_walks_the_state_folders_outermost_first` (`.local/state a link`)
- Name the final component when it is not a folder: `src/install/plan/first_refused_folder_tests.rs::first_refused_folder_walks_the_state_folders_outermost_first` (`.local/state/cctao not a folder`)
- Missing folder stops the walk without refusal: `src/install/plan/first_refused_folder_tests.rs::first_refused_folder_walks_the_state_folders_outermost_first` (`state missing`)
- Permission denial stops the walk and propagates: `src/install/plan/first_refused_folder_tests.rs::first_refused_folder_walks_the_state_folders_outermost_first` (`state denied`)

## flag_value
- Take one value and leave the next flag for the caller: `src/args/flag_value_tests.rs::takes_the_next_argument_and_leaves_the_rest`
- A final flag needs a value and shows the expected form: `src/args/flag_value_tests.rs::flag_last_is_a_missing_value`
- Another flag does not supply a value: `src/args/flag_value_tests.rs::next_argument_starting_with_dash_is_a_missing_value`
- A lone dash does not supply a value: `src/args/flag_value_tests.rs::a_lone_dash_is_not_a_value`
- An empty word reaches target validation as an empty name, not a missing value: `src/args/parse_install_args_tests.rs::an_unknown_or_empty_target_name_is_refused_by_name`

## fnv1a_64
- Empty input yields offset basis: `src/app/fnv1a_64_tests.rs::fnv1a_vectors`
- Single byte vector: `src/app/fnv1a_64_tests.rs::fnv1a_vectors` (`a`)
- Wrapping multibyte vector: `src/app/fnv1a_64_tests.rs::fnv1a_vectors` (`foobar`)

## folder_relative
- Top file gives basename: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`same folder`)
- Descendant uses slashes: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`file below folder`)
- Traverse common ancestor: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`folder is a subfolder`)
- Remove shared subfolder: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`folder is a subfolder, file in it`)
- Reject outside: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`file outside top`)
- Reject ancestor: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`file above top`)
- Require component boundary: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`sibling name prefix`)
- Same path yields dot: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`file is folder`)
- Windows verbatim paths retain components: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`verbatim drive`) (cfg(windows))
- Reject differing Windows prefixes: `src/app/folder_relative_tests.rs::folder_relative_gives_the_path_from_the_folder_or_none_outside_the_top` (`verbatim top, plain file`) (cfg(windows))

## folder_under_home
- Regular file in place of a folder returns None: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`file at folder`)
- Existing plain folder permits a read: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`file`)
- Missing folder prevents the read without creating it: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`missing folder`)
- Absent home gives no readable path: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`no home`)
- Empty home gives no readable path: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`empty home`)
- Folder link blocks access to an existing file: `src/home_files/integration/read_under_home_tests.rs::read_refuses_folder_link`
- Intermediate junction blocks access to the log beneath it: `src/home_files/integration/reparse_look_tests.rs::reparse_folder_is_refused_at_the_look` (cfg(windows))

## follow_file
- A file or missing path keeps its name: `src/home_files/integration/follow_file_tests.rs::follow_file` (`file`, `missing`)
- A link to a file gives the reached file's canonical path: `src/home_files/integration/follow_file_tests.rs::follow_file` (`file link`)
- A dangling link gives `is a link that reaches nothing`: `src/home_files/integration/follow_file_tests.rs::follow_file` (`dangling`)
- A folder or a link to one gives `is not a file`: `src/home_files/integration/follow_file_tests.rs::follow_file` (`folder`, `folder link`)

## follow_folders
- Missing folders give none and nothing is created: `src/home_files/integration/follow_folders_tests.rs::follow_folders` (`missing`)
- A link to a folder on the way continues from the reached folder: `src/home_files/integration/follow_folders_tests.rs::follow_folders` (`middle link (look only)`)
- A file or a link to one on the way gives `is not a folder`: `src/home_files/integration/follow_folders_tests.rs::follow_folders` (`plain file (look only)`, `link to file (look only, a file reparse point on windows)`)
- A dangling link on the way gives `is a link that reaches nothing`: `src/home_files/integration/follow_folders_tests.rs::follow_folders` (`dangling (look only, a file reparse point on windows)`)

## gather_state
- No home has no kept facts: `src/app/gather_state_tests.rs::absent_home` (`unset`)
- Empty home has no kept facts: `src/app/gather_state_tests.rs::absent_home` (`empty`)
- Keep default bounds and installation size: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`populated`)
- Sort telemetry logs and report each: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`populated`)
- Sum key files and report oldest timestamp: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`populated`)
- Missing folders propagate absence and missing config defaults to on: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`empty`)
- Read disabled config: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`off`)
- Reject a linked log by default: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`link`)
- Override facts list the settings in force in name order or an empty list: `src/app/integration/gather_state_tests.rs::gather_state_override_facts` (`name order`, `none`)
- Savings and telemetry file links are refused with ` (override: records_through_links)` unless that setting is in force: `src/app/integration/gather_state_tests.rs::gather_state_file_links` (`savings refused`, `telemetry file refused`, `savings followed`, `telemetry file followed`)
- A dangling savings link with `records_through_links` gives `is a link that reaches nothing` without an override ending: `src/app/integration/gather_state_tests.rs::gather_state_file_links` (`savings dangling`)
- An install record link is refused with ` (override: install_record_through_links)` unless that setting is in force: `src/app/integration/gather_state_tests.rs::gather_state_file_links` (`installed refused`, `installed followed`)
- A link at `imports.jsonl` itself gives `(not read: <why>)` without an override ending: `src/app/integration/gather_state_tests.rs::gather_state_file_links` (`imports refused`)
- Savings, telemetry and session keys follow links in their folder paths with `records_through_links`, regardless of the install setting: `src/app/integration/gather_state_tests.rs::gather_state_folder_links` (`local`, `state`, `cctao`, `telemetry`, `sessions`; `only records`, `both`)
- Without `records_through_links` a link on the way gives the affected savings, telemetry and session keys lines `(not read: <why> (override: records_through_links))`: `src/app/integration/gather_state_tests.rs::gather_state_folder_links` (`local`, `state`, `cctao`, `telemetry`, `sessions`; `none`, `only install`)
- Imports follow the same folder links as the install record with `install_record_through_links`: `src/app/integration/gather_state_tests.rs::gather_state_folder_links` (`local`, `state`, `cctao`; `only install`, `both`)
- Without `install_record_through_links` a folder link gives imports `(not read: <folder> <why> (override: install_record_through_links))`: `src/app/integration/gather_state_tests.rs::gather_state_folder_links` (`local`, `state`, `cctao`; `none`, `only records`)
- Config failure recorded with recording on: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries`
- Name refused ancestor: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries`
- Propagate refusal to descendants: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries`
- Exclude non-jsonl files: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries`
- Ignore non-key and nonregular entries leaving no oldest: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries`
- Read imports log: `src/app/integration/gather_state_tests.rs::unreadable_and_filtered_entries`
- Sessions are marked not read exactly when directory enumeration fails: `src/app/integration/gather_state_tests.rs::conditions_directory_enumeration` (cfg(unix))
- Listing failure shows the folder not read: `src/app/integration/gather_state_tests.rs::listing_fails_not_read`
- Unknown modification time does not erase known oldest: `src/app/integration/gather_state_tests.rs::conditions_unknown_modified` (`unknown.keys`)

## git_blob_at
- Return historical bytes unchanged: `src/app/integration/git_blob_at_tests.rs::history_reads`
- Missing file gives None: `src/app/integration/git_blob_at_tests.rs::history_reads`
- Propagate repository error: `src/app/integration/git_blob_at_tests.rs::history_reads`

## git_commit_details
- Preserve commit author and identity: `tests/world/approvals_real.rs::separate_loosenings_name_their_own_commits`
- Propagate failed lookup: `src/app/integration/git_blob_at_tests.rs::history_reads`

## git_commit_signature
- Supply good signer verdict: `tests/world/approvals_real.rs::signed_by_approver_is_verified`
- Supply unsigned verdict: `tests/world/approvals_real.rs::unsigned_is_not_verified`
- Propagate failed lookup: `src/app/integration/git_blob_at_tests.rs::history_reads`

## git_commits_between
- Exclude base and preserve oldest-first order through head: `src/app/integration/git_blob_at_tests.rs::history_reads`
- Equal endpoints yield no commits: `src/app/integration/git_blob_at_tests.rs::history_reads`
- Propagate listing failure: `src/app/integration/git_blob_at_tests.rs::history_reads`
- Reject malformed revision returned by history: `src/app/git_commits_between_tests.rs::git_commits_between_rows` (`malformed revision returned by history`)

## git_rev_parse
- HEAD resolves to the working copy's commit id: `src/app/git_rev_parse_tests.rs::git_rev_parse_rows` (`copy head`)
- Resolving HEAD outside a working copy returns NotAWorkingCopy: `src/app/git_rev_parse_tests.rs::git_rev_parse_rows` (`outside any copy`)
- Resolve HEAD to commit id: `tests/world/telemetry_real.rs::merged_history_records_first_parent_root_and_fields`
- Unresolved name returns absence: `src/app/git_rev_parse_tests.rs::git_rev_parse_rows` (`unknown name`)
- Missing folder error propagated: `tests/world/check_world_real.rs::toplevel_and_rev_parse_of_a_missing_folder_are_errors`
- Reject malformed resolved revision: `src/app/git_rev_parse_tests.rs::git_rev_parse_rows` (`malformed resolved revision`)

## git_toplevel
- Normalize working-copy root to native components: `tests/world/rules_world_real.rs::toplevel_of_a_repository_is_native`
- Missing folder returns error: `tests/world/check_world_real.rs::toplevel_and_rev_parse_of_a_missing_folder_are_errors`
- A folder below the root gives the repository root: `tests/world/rules_world_real.rs::toplevel_of_a_repository_is_native`

## glob_table_text
- Quote a single glob key and write its codes as an inline array: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`appended after a file with comments and no last line ending`)
- Separate ordered glob entries with a comma and quote each key independently: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a glob string written literal when it holds a backslash and no apostrophe, else basic`)
- Keep multiple codes for one glob together before the next entry: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a [rule.params] table: per glob union, then a new key in it`)

## Harness::folder
- Claude uses .claude: `src/install/harness_folder_tests.rs::each_harness_has_its_dot_folder`
- Codex uses .codex: `src/install/harness_folder_tests.rs::each_harness_has_its_dot_folder`
- Grok uses .grok: `src/install/harness_folder_tests.rs::each_harness_has_its_dot_folder`

## Harness::from_name
- claude selects Claude: `src/install/harness_from_name_tests.rs::from_name_reads_each_name_back`
- codex selects Codex: `src/install/harness_from_name_tests.rs::from_name_reads_each_name_back`
- grok selects Grok: `src/install/harness_from_name_tests.rs::from_name_reads_each_name_back`
- Reject empty input: `src/install/harness_from_name_tests.rs::from_name_refuses_other_text` (`""`)
- Reject different case: `src/install/harness_from_name_tests.rs::from_name_refuses_other_text` (`Claude`)
- Reject unknown names: `src/install/harness_from_name_tests.rs::from_name_refuses_other_text` (`vscode`)
- Reject Cursor: `src/install/harness_from_name_tests.rs::from_name_refuses_other_text` (`cursor`)
- Reject leading space: `src/install/harness_from_name_tests.rs::from_name_refuses_other_text` (`" claude"`)
- Reject a list as a single name: `src/install/harness_from_name_tests.rs::from_name_refuses_other_text` (`claude,codex`)

## Harness::name
- Claude's target is claude: `src/install/harness_name_tests.rs::each_harness_has_its_target_name`
- Codex's target is codex: `src/install/harness_name_tests.rs::each_harness_has_its_target_name`
- Grok's target is grok: `src/install/harness_name_tests.rs::each_harness_has_its_target_name`

## Harness::skill_file
- Claude uses .claude/skills/cctao/SKILL.md below the given home: `src/install/harness_skill_file_tests.rs::the_skill_file_is_under_the_folder_in_base` (`Claude`)
- Grok uses .grok/skills/cctao/SKILL.md below the given project: `src/install/harness_skill_file_tests.rs::the_skill_file_is_under_the_folder_in_base` (`Grok`)
- Codex uses .codex/skills/cctao/SKILL.md below the given base: `src/install/harness_skill_file_tests.rs::the_skill_file_is_under_the_folder_in_base` (`Codex`)

## header_lines
- Return no headers for a top-level assignment: `src/ruff_import/pyproject/header_lines_tests.rs::header_lines_rows` (`no table`)
- Keep the trimmed spelling and decode the key path: `src/ruff_import/pyproject/header_lines_tests.rs::header_lines_rows` (`spaced quoted`)
- Record the nested path of an array header: `src/ruff_import/pyproject/header_lines_tests.rs::header_lines_rows` (`array of tables`)
- Retain the comment in the header text but not its path: `src/ruff_import/pyproject/header_lines_tests.rs::header_lines_rows` (`trailing comment`)
- Skip an array item and count its bytes before the next header: `src/ruff_import/pyproject/header_lines_tests.rs::header_lines_rows` (`array line is not a header`)
- Include consecutive comments, even indented ones, in the next header’s lead: `src/ruff_import/pyproject/header_lines_tests.rs::header_lines_rows` (`comments directly above`)
- Stop the lead at a blank line and keep the headers in file order: `src/ruff_import/pyproject/header_lines_tests.rs::header_lines_rows` (`comments directly above`)
- Count both bytes of CRLF and use the header start when no comments precede it: `src/ruff_import/pyproject/header_lines_tests.rs::header_lines_rows` (`crlf`)

## header_path
- Return the rule key and the array flag for [[rule]]: `src/ruff_import/header_path_tests.rs::header_path_rows` (`array of tables`)
- Split a dotted path and clear the array flag: `src/ruff_import/header_path_tests.rs::header_path_rows` (`dotted table`)
- Keep every path component and set the array flag: `src/ruff_import/header_path_tests.rs::header_path_rows` (`nested array of tables`)
- Trim whitespace and decode the quoted key: `src/ruff_import/header_path_tests.rs::header_path_rows` (`spaced quoted`)
- Exclude the trailing comment from the key: `src/ruff_import/header_path_tests.rs::header_path_rows` (`trailing comment`)
- Reject a bracketed array item followed by a comma: `src/ruff_import/header_path_tests.rs::header_path_rows` (`array item inside a value`)
- Ignore an assignment: `src/ruff_import/header_path_tests.rs::header_path_rows` (`key line`)
- Ignore empty input: `src/ruff_import/header_path_tests.rs::header_path_rows` (`blank`)
- Reject non-comment text following a table header: `src/ruff_import/header_path_tests.rs::header_path_rows` (`trailing text after the header`)

## home_from
- An absolute value gives `Home::Absolute` with the path: `src/home_from_tests.rs::the_home_folder_from_the_value_given` (`set`)
- An unset variable gives `Home::Unset`: `src/home_from_tests.rs::the_home_folder_from_the_value_given` (`unset`)
- An empty variable gives `Home::Unset`: `src/home_from_tests.rs::the_home_folder_from_the_value_given` (`empty`)
- A relative value gives `Home::NotAbsolute` with the value: `src/home_from_tests.rs::the_home_folder_from_the_value_given` (`relative`)
- On Windows `\x` (a root, no drive) gives `Home::NotAbsolute`: `src/home_from_tests.rs::the_home_folder_from_the_value_given` (`rooted without drive`, cfg(windows))
- On Windows `C:x` (a drive, no root) gives `Home::NotAbsolute`: `src/home_from_tests.rs::the_home_folder_from_the_value_given` (`drive relative`, cfg(windows))

## host_from
- Keep absolute home, PATH, executable, working directory and interactive flag: `src/install/host_from_tests.rs::every_value_lands_in_its_field`
- Use no package prefixes on Windows and /opt/homebrew and /usr/local elsewhere: `src/install/host_from_tests.rs::every_value_lands_in_its_field`
- Keep unset PATH absent and noninteractive mode false: `src/install/host_from_tests.rs::an_unset_path_is_none`
- Preserve an explicitly empty PATH: `src/install/host_from_tests.rs::an_empty_path_stays_an_empty_path`
- Missing home names the platform variable and how to set it: `src/install/host_from_tests.rs::home_unset_says_to_set_the_home_variable`
- Missing home takes priority over a missing binary: `src/install/host_from_tests.rs::home_is_checked_before_the_binary`
- Relative home names the path and asks for an absolute home: `src/install/host_from_tests.rs::a_relative_home_says_to_set_an_absolute_home` (`relative home`)
- Relative home takes priority over a missing binary: `src/install/host_from_tests.rs::a_relative_home_is_checked_before_the_binary`
- Executable lookup failure preserves the cause and asks to run from the file: `src/install/host_from_tests.rs::a_missing_binary_says_to_run_cctao_from_its_file_not_to_set_home`
- An empty home value names the home variable and asks for an absolute path: `src/install/host_from_tests.rs::a_relative_home_says_to_set_an_absolute_home` (`empty home`)

## import_done_text
- List new ids and param gains in order: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/ruff.toml`)
- Name kept file and rules without it: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/ruff.toml`)
- Report rename and uncarried settings: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/ruff.toml`)
- Per-file-only gain counts as params: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/.ruff.toml`)
- No exclusions omits warning: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/.ruff.toml`)
- No new rules still lists config and parameter gains: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/pyproject.toml`)
- Cut instead of rename without kept file: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/pyproject.toml`)
- Record path and restore command included: `src/app/import_done_text_tests.rs::import_done_text_rows` (`/p/pyproject.toml`)

## import_hash
- Empty bytes carry fnv1a64 prefix: `src/app/import_hash_tests.rs::import_hash_rows`
- Lowercase 16-digit single byte vector: `src/app/import_hash_tests.rs::import_hash_rows` (`a`)
- Multiple-byte vector: `src/app/import_hash_tests.rs::import_hash_rows` (`foobar`)

## import_home
- Import with a home that is not absolute is the usage error `<VAR> is not absolute (<value>)`: `src/app/import_home_tests.rs::import_home_refuses_a_relative_home_except_for_a_dry_run` (`import relative`)
- Restore with a home that is not absolute is the same usage error: `src/app/import_home_tests.rs::import_home_refuses_a_relative_home_except_for_a_dry_run` (`restore relative`)
- A dry run with a home that is not absolute gets no home, as with an unset one: `src/app/import_home_tests.rs::import_home_refuses_a_relative_home_except_for_a_dry_run` (`dry run relative`)
- An absolute home is passed on for import and dry run: `src/app/import_home_tests.rs::import_home_refuses_a_relative_home_except_for_a_dry_run` (`import absolute`, `dry run absolute`)
- An unset home gives no home: `src/app/import_home_tests.rs::import_home_refuses_a_relative_home_except_for_a_dry_run` (`restore unset`)

## import_preview_text
- No additions or optional operations leave header and dry-run marker: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`no edits`)
- Indent added blocks in order including unterminated lines: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`rename, with entries not carried`)
- Rename identifies both paths without write or cut: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`rename, with entries not carried`)
- List every uncovered setting in order: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`rename, with entries not carried`)
- Include optional settings write: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`cut, with tao-ruff.toml`)
- Show cut paths and offsets in piece order: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`cut, with tao-ruff.toml`)
- Blank lines stay unindented: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`cut, with tao-ruff.toml`)
- No rename or uncovered lines when absent: `src/output/import_preview_text_tests.rs::import_preview_text_lists_the_writes_the_rename_or_cut_and_what_is_not_carried` (`cut, with tao-ruff.toml`)

## import_record_line
- Ruff rename records the old path, null cut destination, empty cut list and written path and hash in one JSON object: `src/home_files/import_record_line_tests.rs::import_record_line_is_the_exact_json_line` (`renamed`)
- Pyproject cut records the destination, null rename, ordered offsets, escaped bytes and optional anchors with no written files: `src/home_files/import_record_line_tests.rs::import_record_line_is_the_exact_json_line` (`cut`)
- Both written file paths and hashes survive a round trip in order: `src/home_files/open_imports_tests.rs::open_imports_reads_back_what_import_record_line_wrote` (`vec![cut_import()]`)

## import_record_of
- A rename without tao-ruff records only the rule file in written, sets renamed and leaves cut_to empty: `src/app/import_record_of_tests.rs::import_record_of_rows` (`rename without tao-ruff`)
- A cut with tao-ruff records the rule file, tao-ruff.toml, the .old file and the kept pyproject.toml in order: `src/app/import_record_of_tests.rs::import_record_of_rows` (`cut with tao-ruff`)
- Rename records old path and hashes for rule and optional config: `src/app/import_record_of_tests.rs::import_record_of_rows` (`rename with tao-ruff`)
- Cut records ordered pieces and hashes for concatenated backup and kept text: `src/app/import_record_of_tests.rs::import_record_of_rows` (`cut with tao-ruff`)
- Store UTC timestamp, top, rules and settings: `src/app/import_record_of_tests.rs::import_record_of_rows` (`cut with tao-ruff`)

## import_ruff
- Input problems go to stdout with exit 2: `src/app/integration/import_ruff_tests.rs::import_channels` (`invalid`)
- Write failure goes to stderr with rollback and exit 2: `src/app/integration/import_ruff_tests.rs::import_channels` (`blocked`)
- Success prints record path on stdout and exits zero: `src/app/integration/import_ruff_tests.rs::import_channels` (`success`)
- Plan refusal on stderr leaves files untouched: `src/app/integration/import_restore_tests.rs::rejected_settings_import_refuses_without_changes`
- Preview rename or cut without writes: `src/app/integration/import_restore_tests.rs::dry_run_describes_move_without_changes`
- Read-back problems go to stderr after restoring rules: `src/app/integration/import_ruff_tests.rs::conditions_import_read_back`
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## import_rule_text
- Preserve comments and append a named rule with config and both params: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`appended after a file with comments and no last line ending`)
- Use CRLF for all appended lines in a CRLF file: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`CRLF kept`)
- Report a config-only edit without moving comments or changing the params table: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`config alone: after the rule's last key line, before its comments and its [rule.params] table`)
- Report config before params for a rule gaining both: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`config then params, after a last line with no ending`)
- Report each new param separately and preserve the next rule: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`own rule with no params: lines after its last key`)
- Replace only the ignore value and keep its comment: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`union into a one-line params.ignore, comment kept`)
- Update and extend an existing params table: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a [rule.params] table: per glob union, then a new key in it`)
- Report the added param on an existing override: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a set's rule with an override`)
- Report a newly appended override as one addition: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a set's rule with no override gets one`)
- Refuse inline params and name the dotted-key remedy: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`inline params refused`)
- Refuse a multiline value and name the dotted-key remedy: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a value across lines refused`)
- Reject an edit that leaves invalid TOML in the rule file: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`edit rules`)
- Append rules for both selected checks while keeping the original comment: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`ruff.toml`)
- Return only the TOML parser's first diagnostic line when an empty plan leaves invalid text: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`invalid TOML with an empty plan`)

## imports_path
- Place imports.jsonl under home state folder: `src/app/imports_path_tests.rs::imports_path_is_under_the_state_folder`

## ImportWorld::real
- Real repository and ruff verdict allow successful import: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_import_preserves_findings`
- Import records the passed clock's current seconds: `src/app/integration/run_import_tests.rs::import_world_real_records_the_clock_time`

## InstallHost::real
- Missing home reaches install as a usage error: `src/app/run_tests.rs::a_command_needing_the_home_folder_exits_2_when_none_is_passed` (`install`)
- Missing home reaches uninstall as a usage error: `src/app/run_tests.rs::a_command_needing_the_home_folder_exits_2_when_none_is_passed` (`uninstall`)
- With no placed binary, install copies the running executable into the supplied home: `tests/validation/install_temp_home.rs::install_y_places_cctao_and_the_skill_and_uninstall_removes_them`
- Running the installed copy again produces no placement line: `tests/validation/install_temp_home.rs::install_y_places_cctao_and_the_skill_and_uninstall_removes_them`
- A home alias that resolves to the running executable takes the placed spelling: `tests/install/placement.rs::a_home_alias_resolving_to_the_running_binary_takes_the_placed_spelling` (cfg(unix))

## InstallPaths::under
- Home-relative bin and state folders contain cctao and installed respectively: `src/install/install_paths_under_tests.rs::the_paths_under_a_home` (cfg(unix))
- Windows home-relative bin and state folders contain cctao.exe and installed respectively: `src/install/install_paths_under_tests.rs::the_paths_under_a_home` (cfg(windows))

## is_placed
- Failed canonicalization does not identify the placed executable: `src/install/is_placed_tests.rs::is_placed_compares_canonical_paths` (`canonicalize failed`)
- Matching canonical paths identify the placed executable: `src/install/is_placed_tests.rs::is_placed_compares_canonical_paths` (`same path`)
- A distinct canonical executable does not match the placed path: `src/install/is_placed_tests.rs::is_placed_compares_canonical_paths` (`distinct path`)
- ASCII case differences prevent a match: `src/install/is_placed_tests.rs::is_placed_compares_canonical_paths` (`ASCII case differs`) (cfg(unix))
- ASCII case differences still match: `src/install/is_placed_tests.rs::is_placed_compares_canonical_paths` (`ASCII case differs`) (cfg(windows))

## json_controls
- DEL and C1 become four-digit JSON escapes from `\u007f` through `\u009f`: `src/app/json_controls_tests.rs::control_escape_json_rows` (`del`, `c1 first`, `c1 last`)
- Tilde and nonbreaking space stay unchanged: `src/app/json_controls_tests.rs::control_escape_json_rows` (`tilde`, `nonbreaking space`)
- An existing `\u001b` escape stays unchanged: `src/app/json_controls_tests.rs::control_escape_json_rows` (`already escaped`)
- DEL and CSI among letters become `\u007f` and `\u009b` without changing the letters: `src/app/json_controls_tests.rs::control_escape_json_rows` (`mixed`)
- The serialized string contains no raw controls and parses back to the original string: `src/app/json_controls_tests.rs::control_escape_json_rows` (`escape`, `carriage return`, `bell`, `nul`, `del`, `c1 first`, `csi`, `c1 last`)

## judge_case
- An unavailable rule with no cause gives NotAvailable with no cause: `src/app/judge_case_tests.rs::judge_case_rows` (`not available without a cause`)
- A failed rule with no exit code and non-empty stderr gives Broken with the last non-blank stderr line: `src/app/judge_case_tests.rs::judge_case_rows` (`failed with no code, non-empty stderr`)
- Single expected finding holds: `src/app/judge_case_tests.rs::judge_case_rows` (`failing held`)
- No finding breaks failing case: `src/app/judge_case_tests.rs::judge_case_rows` (`failing gave none`)
- Missing line mismatches positive expectation: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, finding with no line, expected line 3`)
- Missing line matches zero: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, finding with no line, expected line 0`)
- Format unnumbered finding without line: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, two findings, one with no line`)
- Reject different line: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, wrong line`)
- Reject different path: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, wrong path`)
- Normalized expected path matches its finding: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, normalized expected path`)
- Refused expected path never matches and is named as written: `src/app/judge_case_tests.rs::judge_case_rows` (`invalid expected path`)
- Reject different rule: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, wrong rule`)
- Reject extra findings: `src/app/judge_case_tests.rs::judge_case_rows` (`failing, two findings, one of them right`)
- Empty passing case holds: `src/app/judge_case_tests.rs::judge_case_rows` (`passing held`)
- Finding breaks passing case: `src/app/judge_case_tests.rs::judge_case_rows` (`passing gave one`)
- Retain reason and availability cause: `src/app/judge_case_tests.rs::judge_case_rows` (`not available`)
- Use exit code and last nonblank stderr: `src/app/judge_case_tests.rs::judge_case_rows` (`failed with a code, stderr's last non-blank line`)
- No exit and no detail: `src/app/judge_case_tests.rs::judge_case_rows` (`failed with no code, empty stderr`)

## kept_foreign
- An absent file is not kept and produces no output: `src/install/disk/kept_foreign_tests.rs::kept_foreign_reports_only_unrecorded_files` (`absent`)
- A recorded file is not kept and produces no output: `src/install/disk/kept_foreign_tests.rs::kept_foreign_reports_only_unrecorded_files` (`recorded`)
- Keep an unrecorded file and report its path and the instruction to move it away and reinstall: `src/install/disk/kept_foreign_tests.rs::kept_foreign_reports_only_unrecorded_files` (`unrecorded`)
- Return a link-information error other than NotFound, naming the path, without writing a kept notice: `src/install/disk/kept_foreign_tests.rs::kept_foreign_reports_only_unrecorded_files` (`link info failed`)
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## key_line_of
- Read a string id for the rule gaining params: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`own rule with no params: lines after its last key`)
- Resolve a dotted key and delimit its value without consuming spaces or a trailing comment: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`union into a one-line params.ignore, comment kept`)
- Read a one-line inline table before its comment: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a [rule.params] table: per glob union, then a new key in it`)
- Recognize params as a single key rather than a dotted path: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`inline params refused`)
- Identify the dotted key even when its value is incomplete on that line: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a value across lines refused`)
- Leave a malformed key inside a multiline fix untouched and insert the real param after the string: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`invalid key inside a multiline fix`)
- Preserve a hash inside a quoted code and the separate trailing comment: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`hash in a code before a comment`)

## left_folders
- Present folders are kept in record order: `src/app/left_folders_tests.rs::left_folders_rows` (`present`)
- Missing folders are dropped: `src/app/left_folders_tests.rs::left_folders_rows` (`missing`)
- An unreadable folder is kept: `src/app/left_folders_tests.rs::left_folders_rows` (`unreadable`)
- A file entry is skipped even when the file exists: `src/app/left_folders_tests.rs::left_folders_rows` (`present file skipped`)
- No remaining folders and no fallback give an empty result: `src/app/left_folders_tests.rs::left_folders_rows` (`none left, no fallback`)
- No observable leftover folder after failure defaults to state folder: `src/app/left_folders_tests.rs::left_folders_rows` (`none left, state folder`)

## leftover_folders_next
- Name one folder and empty-only removal: `src/app/leftover_folders_next_tests.rs::one_folder_is_named_with_the_empty_only_instruction`
- Preserve multiple folder order: `src/app/leftover_folders_next_tests.rs::three_folders_are_named_in_the_given_order`

## list_text
- Write one code as a quoted array element: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`appended after a file with comments and no last line ending`)
- Quote each code and separate entries with comma and space in input order: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`union into a one-line params.ignore, comment kept`)

## log_facts
- Absent log stays missing: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record`
- Non-text log not read: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record`
- Empty log has zero lines and no last entry: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`empty`)
- Blank log has no last entry: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`blank`)
- Invalid tail does not fall back: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`broken tail`)
- Time required: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`missing time`)
- Folder required: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`missing folder`)
- Time must be string: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`numeric time`)
- Folder must be string: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`numeric folder`)
- Skip trailing whitespace but count lines: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`blank tail`)
- Missing older file recorded: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record`
- Refused older file recorded: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record`
- Record bytes, lines, older length and last fields: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`populated`)
- Refused log not read: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`link`)

## look
- Not found gives missing: `src/app/integration/look_tests.rs::path_kinds`
- Accept regular file metadata: `src/app/integration/look_tests.rs::path_kinds`
- Accept directory metadata: `src/app/integration/look_tests.rs::path_kinds`
- Directory refused as file: `src/app/integration/look_tests.rs::path_kinds` (`wrong file`)
- File refused as directory: `src/app/integration/look_tests.rs::path_kinds` (`wrong folder`)
- Other errors give refusal reason: `src/app/integration/look_tests.rs::path_kinds` (`metadata error`)
- Symlink not followed: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`link`)

## look_again
- A link replacing a folder gets the link refusal: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`folder now a link`)
- A new link at an absent path is refused: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`absent now a link`)
- A nonfolder replacing a folder gets the nonfolder refusal: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`folder now not a folder`)
- A repeated refusal gives the current reason: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`refusal reason changed`)
- Keep a matching identity: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`same folder`)
- Accept two folders without identities: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`same folder, no identity`)
- Reject an inode change: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`other inode`)
- Reject a device change: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`other device`)
- Reject a vanished folder: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`folder gone`)
- Keep an absent path absent: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`still absent`)
- Keep the identity of a newly created folder: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`made since`)
- A refused path becoming absent counts as changed: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`refused then absent`)
- A refused path becoming a folder counts as changed: `src/install/plan/look_again_tests.rs::look_again_keeps_the_same_folder_and_refuses_any_other` (`refused then a folder`)

## look_folder
- Missing .local permits an uninstall with nothing to remove: `tests/install/state_folders.rs::uninstall_without_local_folder_succeeds`
- A regular file is not a state folder: `tests/install/state_folders.rs::install_state_file`
- Identify a symbolic link rather than following it: `tests/install/state_folders.rs::install_state_link` (cfg(unix))
- Identify a junction as a reparse point: `tests/install/state_folders.rs::install_state_junction` (cfg(windows))
- Distinguish a replacement directory at the same path: `tests/install/state_folders.rs::state_race_install_other_folder` (cfg(unix))
- Permission denied reading under an unsearchable .local makes install fail before placement: `tests/install/state_folders.rs::state_folder_metadata_denied_stops_install_before_placement` (cfg(unix))
- A plain folder replaced by another plain folder at the same path is not refused, as no identity is kept: `tests/install/state_folders.rs::state_race_install_accepts_other_plain_folder` (cfg(windows))

## look_folder_through_links
- A missing path gives absent: `src/app/integration/state_swap_install_tests.rs::look_folder_through_links_reports_the_reached_folder` (`absent`)
- A folder and a link to it give the same reached folder identity: `src/app/integration/state_swap_install_tests.rs::look_folder_through_links_reports_the_reached_folder` (`plain folder`, `folder link`)
- A file or link to one gives `is not a folder`: `src/app/integration/state_swap_install_tests.rs::look_folder_through_links_reports_the_reached_folder` (`plain file`, `file link`)
- A dangling link gives `is a link that reaches nothing`: `src/app/integration/state_swap_install_tests.rs::look_folder_through_links_reports_the_reached_folder` (`dangling link`)

## look_refusal
- Accept a regular file when a file is wanted: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`plain file`)
- Accept a directory when a folder is wanted: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`plain folder`)
- Refuse a file with the reparse attribute: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`reparse file`)
- A reparse point takes precedence over a symbolic link: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`reparse symlink`)
- Refuse a folder with the reparse attribute: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`reparse folder`)
- Report a symbolic link before a missing file type: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`file symlink`)
- Report a symbolic link before a missing folder type: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`folder symlink`)
- A directory is not a file: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`folder wanted file`)
- A regular file is not a folder: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`file wanted folder`)
- An entry of neither kind is not a file: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`neither wanted file`)
- An attribute word without the reparse bit is not a reparse point: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`other attributes`)
- The reparse bit refuses with other attribute bits set: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`reparse with other attributes`)
- The reparse bit takes precedence over a symbolic link and the wrong kind: `src/look_refusal_tests.rs::look_refusal_puts_reparse_first` (`reparse symlink wrong kind`)

## LookWhy::fmt
- A reparse point gives `is a reparse point`: `src/look_why_display_tests.rs::display` (`reparse`)
- A symbolic link gives `is a symbolic link`: `src/look_why_display_tests.rs::display` (`symlink`)
- A non-folder gives `is not a folder`: `src/look_why_display_tests.rs::display` (`folder`)
- A non-file gives `is not a file`: `src/look_why_display_tests.rs::display` (`file`)
- A dangling link gives `is a link that reaches nothing`: `src/look_why_display_tests.rs::display` (`dangling`)

## LookWhy::with_setting
- A symbolic link or reparse point refusal ends in ` (override: <setting>)`: `src/look_why_with_setting_tests.rs::with_setting` (`symlink`, `reparse`)
- `is not a folder` and `is a link that reaches nothing` have no override ending: `src/look_why_with_setting_tests.rs::with_setting` (`folder`, `dangling`)
- A `NotAFile` why gets no `(override: ...)` ending: `src/look_why_with_setting_tests.rs::with_setting` (`not a file`)

## loosened_entries
- Missing HEAD refused: `src/app/integration/loosened_entries_tests.rs::head_errors` (`unborn`)
- HEAD read error names base: `src/app/integration/loosened_entries_tests.rs::head_errors` (`missing folder`)
- History failure names revision: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`commits since the base unreadable`)
- Named file failure reaches caller: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rule check file unreadable`)
- Unchanged rule file yields none: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`nothing loosened`)
- Keep rule and ungoverned exception order: `tests/world/rules_loosened_real.rs::rule_and_exception_kinds_in_order`
- Verified exception carries approval and maker: `tests/world/approvals_real.rs::author_approver_ignores_case`
- Unverified exception carries reason without maker: `tests/world/approvals_real.rs::working_tree_exception_is_not_committed`
- Ordinary loosenings have separate authors and no approval: `tests/world/approvals_real.rs::separate_loosenings_name_their_own_commits`
- Changed external check names maker: `tests/world/approvals_real.rs::edited_ast_grep_file_names_its_commit`
- Attribute changed absolute config inside repository: `tests/world/rules_loosened_real.rs::absolute_inside_config_file_is_read`
- Reject absolute outside file: `tests/world/rules_loosened_real.rs::outside_absolute_check_file_is_refused`
- Resolve existing alias before containment check: `tests/world/rules_loosened_real.rs::symlinked_alias_inside_is_read`
- Changed project settings attributed to commit: `src/app/integration/run_loosened_tests.rs::settings_win_and_the_project_ruff_settings_are_listed` (`ruff.toml beside the rule file changed`)
- Unchanged settings skipped: `src/app/integration/run_loosened_tests.rs::settings_win_and_the_project_ruff_settings_are_listed` (`ruff.toml unchanged`)
- Bare filename uses current directory: `src/app/integration/loosened_entries_tests.rs::conditions_signature_error`
- Signature failure becomes usage error: `src/app/integration/loosened_entries_tests.rs::conditions_signature_error`
- Named file attribution read failure becomes usage error: `src/app/integration/loosened_entries_tests.rs::conditions_file_errors` (`named attribution`)
- Ruff top lookup failure becomes usage error: `src/app/integration/loosened_entries_tests.rs::conditions_file_errors` (`top`)
- Ruff settings lookup failure becomes usage error: `src/app/integration/loosened_entries_tests.rs::conditions_file_errors` (`settings`)
- Ruff attribution failure becomes usage error: `src/app/integration/loosened_entries_tests.rs::conditions_file_errors` (`ruff attribution`)
- Missing path resolves through nearest canonical ancestor: `src/app/integration/loosened_entries_tests.rs::conditions_missing_paths` (`nearest`)
- No canonical ancestor preserves supplied path: `src/app/integration/loosened_entries_tests.rs::conditions_missing_paths` (`no ancestor`)

## loosened_json
- No loosening gives count zero and no entries: `tests/world/rules_loosened_real.rs::unchanged_is_not_loosened` (`TIGHT_BASE`)
- Keep path, base, count and ordered kind names: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Include before only when supplied: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Include after only when supplied: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Known attribution includes full commit and author: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Unknown attribution has null who: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Only include supplied reasons: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Only include supplied approvals: `src/output/loosened_json_tests.rs::every_kind_with_only_the_values_it_has`
- Every loosening kind serializes to a JSON value with present and absent before and after fields: `src/output/loosened_json_tests.rs::every_loosening_serializes_to_a_value`
- ESC, NUL and CR in rule file path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/loosened_json_tests.rs::outside_strings_escape_control_characters` (`esc in rule file path`, `nul in rule file path`, `cr in rule file path`)
- ESC, NUL and CR in base are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/loosened_json_tests.rs::outside_strings_escape_control_characters` (`esc in base`, `nul in base`, `cr in base`)
- ESC, NUL and CR in commit are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/loosened_json_tests.rs::outside_strings_escape_control_characters` (`esc in commit`, `nul in commit`, `cr in commit`)
- ESC, NUL and CR in author are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/loosened_json_tests.rs::outside_strings_escape_control_characters` (`esc in author`, `nul in author`, `cr in author`)
- ESC, NUL and CR in about are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/loosened_json_tests.rs::outside_strings_escape_control_characters` (`esc in about`, `nul in about`, `cr in about`)
- ESC, NUL and CR in before are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/loosened_json_tests.rs::outside_strings_escape_control_characters` (`esc in before`, `nul in before`, `cr in before`)
- ESC, NUL and CR in after are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/loosened_json_tests.rs::outside_strings_escape_control_characters` (`esc in after`, `nul in after`, `cr in after`)
- ESC, NUL and CR in why are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/loosened_json_tests.rs::outside_strings_escape_control_characters` (`esc in why`, `nul in why`, `cr in why`)
- ESC, NUL and CR in approval are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/loosened_json_tests.rs::outside_strings_escape_control_characters` (`esc in approval`, `nul in approval`, `cr in approval`)

## loosened_text
- No loosening gives count zero and no entries: `tests/world/rules_loosened_real.rs::unchanged_is_not_loosened` (`TIGHT_BASE`)
- Ordered entries follow path, base and count: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order`
- Optional before precedes optional after: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order`
- Long commits truncate to twelve characters after author: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order`
- Print reason without author: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order`
- Omit approvals: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order`
- No attribution or reason adds nothing: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order` (`neither`)
- Short commit stays intact and author wins over reason: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order` (`short`)
- Twelve characters stay intact: `src/output/loosened_text_tests.rs::every_kind_one_line_each_in_order` (`exact`)

## make_dirs
- Make each missing folder through the files port, outermost first, and record only those it made: `src/install/disk/apply_install_tests.rs::apply_install_creates_and_records_missing_folders` (`made`)
- A folder the port cannot make stops install with the folder's path and records nothing: `src/install/disk/apply_install_tests.rs::apply_install_creates_and_records_missing_folders` (`make dir fails`)
- Create missing state ancestors and report each newly made folder if recording fails: `tests/install/record.rs::first_install_failed_record_names_every_uncovered_path`
- Record a newly created bin for removal: `tests/install/uninstall.rs::uninstall_removes_bin_directory_created_by_install`
- Exclude an existing harness directory from newly created skill folders: `tests/install/record.rs::reinstall_failed_record_names_new_skill_paths_as_uncovered`
- A file blocking the skill directory causes an install error without changing the file: `src/app/integration/run_install_tests.rs::install_reports_output_failure`
- A dangling project .claude symlink makes local install fail without replacing the link or creating its target: `tests/install/harnesses.rs::local_install_leaves_a_dangling_harness_link_untouched` (cfg(unix))

## make_folder
- An available first name is created, initialized as a repository and returned: `src/app/make_folder_tests.rs::make_folder_rows` (`first name free`)
- Existing generated folder retries: `src/app/make_folder_tests.rs::make_folder_rows` (`taken name`)
- Other creation failures propagate: `src/app/make_folder_tests.rs::make_folder_rows` (`creation fails`)
- Initialization error removes temporary directory: `src/app/make_folder_tests.rs::make_folder_rows` (`init fails`)

## make_folders
- Missing folders on the way are made and the folder reached is returned: `src/home_files/integration/follow_folders_tests.rs::follow_folders` (`make`)
- A link to a folder on the way continues from the reached folder, where the rest is made: `src/home_files/integration/follow_folders_tests.rs::follow_folders` (`middle link`)
- A file or a link to one on the way gives `is not a folder`: `src/home_files/integration/follow_folders_tests.rs::follow_folders` (`plain file`, `link to file (a file reparse point on windows)`)
- A dangling link on the way gives `is a link that reaches nothing` without creating its target: `src/home_files/integration/follow_folders_tests.rs::follow_folders` (`dangling (a file reparse point on windows)`)

## metadata_refusal
- Accept regular file metadata for a file: `src/app/integration/look_tests.rs::path_kinds`
- Accept directory metadata for a folder: `src/app/integration/look_tests.rs::path_kinds`
- Refuse a directory where a file is wanted: `src/app/integration/look_tests.rs::path_kinds` (`wrong file`)
- Refuse a regular file where a folder is wanted: `tests/install/state_folders.rs::install_state_file`
- Refuse a symbolic link at a file path: `tests/install/record.rs::a_symlink_at_the_record_path_is_refused_and_its_target_untouched` (cfg(unix))
- Refuse a symbolic link at a folder path: `tests/install/state_folders.rs::install_state_link` (cfg(unix))
- Report a junction at a file path as a reparse point: `tests/install/record.rs::reparse_record_junction_is_refused_by_install_and_uninstall` (cfg(windows))
- Report a junction at a folder path as a reparse point: `src/home_files/integration/reparse_look_tests.rs::reparse_folder_is_refused_at_the_look` (cfg(windows))

## move_settings
- Standalone settings renamed intact: `src/app/integration/import_restore_tests.rs::import_and_restore_settings`
- Project tables backed up and remainder preserved: `src/app/integration/import_restore_tests.rs::import_and_restore_settings`
- Rename failure identifies destination: `src/app/integration/move_settings_tests.rs::failed_moves` (`rename missing`)
- Backup creation failure preserves existing file: `src/app/integration/move_settings_tests.rs::failed_moves` (`cut occupied`)
- Metadata failure removes new backup: `src/app/integration/move_settings_tests.rs::failed_moves` (`cut missing`)
- Failed replacement after reading mode removes backup: `src/app/integration/move_settings_tests.rs::conditions_cut_replacement`

## native_absolute
- Use the native root and separators, `C:\h\.local\bin` on Windows and `/h/.local/bin` elsewhere: `src/native_absolute_tests.rs::absolute_text_uses_the_platform_root_and_separators` (`/h/.local/bin`)
- Drop repeated and trailing separators: `src/native_absolute_tests.rs::absolute_text_uses_the_platform_root_and_separators` (`/h//.local/bin/`)

## new_rule_lines
- Write a Ruff quality warning with id, check and check-specific fix but no config or params: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`CRLF kept`)
- Put config after the fix and before the two dotted params: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`appended after a file with comments and no last line ending`)
- Write per-file ignores without config or an ignore line: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a glob string written literal when it holds a backslash and no apostrophe, else basic`)

## next_header
- Skip nested array items and stop at the following rule: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`own rule with no params: lines after its last key`)
- Stop at a params subtable before inserting config: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`config alone: after the rule's last key line, before its comments and its [rule.params] table`)
- Use the end of the file when no header follows: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`config then params, after a last line with no ending`)

## next_step
- Exit 0 ignores fixes and causes: `src/output/next_step_tests.rs::exit_0_has_nothing_to_do_whatever_the_other_arguments`
- Exit 0 with an uncertain entry gives `nothing to fix in what was checked; the uncertain entries above were not checked clean`: `src/output/next_step_tests.rs::exit_0_has_nothing_to_do_whatever_the_other_arguments` (`text uncertain`)
- Exit 0 with an uncertain entry under JSON gives `nothing to fix in what was checked; the entries in uncertain were not checked clean`: `src/output/next_step_tests.rs::exit_0_has_nothing_to_do_whatever_the_other_arguments` (`json uncertain`)
- Exit 1 names exception and rule path: `src/output/next_step_tests.rs::exit_1_fixes_the_findings_or_adds_an_exception_to_the_rule_file`
- Exit 2 uses fix: `src/output/next_step_tests.rs::exit_2_gives_the_fix`
- Exit 2 without fix points to error: `src/output/next_step_tests.rs::exit_2_without_a_fix_points_at_the_error`
- Exit 3 names missing engine: `src/output/next_step_tests.rs::exit_3_names_the_engine_to_install`
- Multiple installs in input order: `src/output/next_step_tests.rs::exit_3_names_two_engines_in_the_order_given`
- No entries give generic install advice: `src/output/next_step_tests.rs::exit_3_with_no_entries_speaks_of_the_engines_not_available`
- Ting alone gets no install advice: `src/output/next_step_tests.rs::exit_3_with_only_ting_says_its_checks_are_not_available_yet`
- Ting before engine follows install: `src/output/next_step_tests.rs::exit_3_with_ting_first_installs_the_others_and_says_ting_is_not_available_yet`
- Ting between engines preserves install order: `src/output/next_step_tests.rs::exit_3_with_ting_in_the_middle_keeps_the_others_in_the_order_given`
- Unknown check follows missing engine: `src/output/next_step_tests.rs::next_step_missing_engine_and_unknown_check_combine_into_one_next_step`
- Repeated project cause printed once: `src/output/next_step_tests.rs::exit_3_names_the_same_cause_once`
- Install once then causes then Ting: `src/output/next_step_tests.rs::exit_3_puts_install_then_causes_then_ting`
- Only engine absence warrants install: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path`
- Exit 4 raises security findings: `src/output/next_step_tests.rs::exit_4_raises_the_security_findings`
- Exit 5 uses supplied fix: `src/output/next_step_tests.rs::exit_5_gives_the_base_fix_else_points_at_the_engine_output`
- Exit 5 without fix directs to engine output: `src/output/next_step_tests.rs::exit_5_gives_the_base_fix_else_points_at_the_engine_output`
- Exit 7 falls back to output: `src/output/next_step_tests.rs::unknown_codes_point_at_the_output`
- Maximum exit falls back to output: `src/output/next_step_tests.rs::unknown_codes_point_at_the_output`
- Exit 6 text references uncovered rules and path: `src/output/next_step_tests.rs::next_step_exit_6_names_the_rule_file`
- Exit 6 JSON names covers_nothing and path: `src/output/next_step_tests.rs::next_step_exit_6_under_json_names_covers_nothing_and_the_rule_file`
- Install by cause even with nonstandard wording: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`EngineNotOnPath`)
- Missing helper prints engine and why, not install: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`HelperNotOnPath`)
- Absent classification prints why: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`None`)
- Unknown check alone retains diagnosis: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`UnknownCheck`)
- No Cargo project adds location guidance: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`NoCargoProject`)
- Other cause prints only engine and why before alternative: `src/output/next_step_tests.rs::exit_3_installs_only_for_an_engine_not_on_path` (`Other`)

## not_read_line
- No completed run suppresses warning: `src/app/not_read_line_tests.rs::not_read_line_rows` (`none completed`)
- Config does not override incomplete run: `src/app/not_read_line_tests.rs::not_read_line_rows` (`none completed with config`)
- No unread settings gives none: `src/app/not_read_line_tests.rs::not_read_line_rows` (`nothing unread`)
- Name unread and config paths: `src/app/not_read_line_tests.rs::not_read_line_rows` (`one unread, one passed`)
- Join unread paths: `src/app/not_read_line_tests.rs::not_read_line_rows` (`two unread`)
- Join passed configs: `src/app/not_read_line_tests.rs::not_read_line_rows` (`two passed: a rule with its own config`)
- Report isolated mode: `src/app/not_read_line_tests.rs::not_read_line_rows` (`none passed`)

## oid_of_revision
- Absent revision stays absent: `src/app/oid_of_revision_tests.rs::revision_answers_become_oids_or_fail` (`none`)
- Parse full id: `src/app/oid_of_revision_tests.rs::revision_answers_become_oids_or_fail` (`40 hex`)
- Short id fails: `src/app/oid_of_revision_tests.rs::revision_answers_become_oids_or_fail` (`short`)
- Invalid digits fail: `src/app/oid_of_revision_tests.rs::revision_answers_become_oids_or_fail` (`non-hex`)

## only_paths
- No paths selects all: `src/app/only_paths_tests.rs::no_paths_is_the_whole_tree`
- Return relative folder: `src/app/only_paths_tests.rs::a_relative_folder_is_relative_to_the_rule_file_folder`
- Drop trailing slash: `src/app/only_paths_tests.rs::a_trailing_slash_is_removed_from_a_folder`
- Drop leading dot: `src/app/only_paths_tests.rs::a_leading_dot_is_removed_from_a_folder`
- Parent resolving to root selects all: `src/app/only_paths_tests.rs::parent_from_a_subfolder_is_the_whole_tree`
- Preserve order from cwd: `src/app/only_paths_tests.rs::relative_paths_are_taken_from_cwd_in_the_order_given`
- Normalize dot components lexically: `src/app/only_paths_tests.rs::dot_and_dot_dot_are_resolved_without_the_disk`
- A `..` after a link is resolved as text, `a/link/../b` giving `a/b`: `src/app/only_paths_tests.rs::dot_and_dot_dot_are_resolved_without_the_disk` (`link parent is lexical`)
- Normalize rule folder: `src/app/only_paths_tests.rs::the_folder_is_normalised_too`
- Relativize absolute descendant: `src/app/only_paths_tests.rs::an_absolute_path_inside_the_folder_stays_as_given`
- Reject outside path: `src/app/only_paths_tests.rs::a_path_outside_the_folder_is_a_usage_error`
- Require component prefix: `src/app/only_paths_tests.rs::a_sibling_folder_sharing_a_name_prefix_is_outside`
- Root argument selects all: `src/app/only_paths_tests.rs::the_folder_itself_is_the_whole_tree`
- Reject non-UTF-8 component: `src/app/only_paths_tests.rs::a_path_that_is_not_utf8_is_a_usage_error`
- Validate all before accepting whole tree: `src/app/only_paths_tests.rs::a_path_outside_beside_the_folder_itself_is_still_a_usage_error`

## open_imports
- Empty log gives no imports: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`none`)
- Unclosed rename retains its paths and written hash: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`one open`)
- Later restore matching folder and time closes the import: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`one closed`)
- Same import time in another folder does not close it: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`a restore of another folder`)
- Earlier restore does not close a later import: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`a restore before the import`)
- Different time in the same folder leaves the cut import open with both pieces and written files: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`two imports one closed`)
- Two open imports come back last line first: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`two open imports of one folder, newest first`)
- Invalid JSON does not stop later reads: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`bad lines skipped`)
- Incomplete import without an engine adds nothing: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`missing engine`)
- Restore without its own time closes nothing: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`bad lines skipped`)
- Final newline preserves both records in reverse order: `src/home_files/open_imports_tests.rs::open_imports_reads_back_what_import_record_line_wrote` (`vec![renamed_import(), cut_import()]`)
- One restore closes both duplicate imports: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`restore closes duplicate imports`)
- Unknown record kind adds no import: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`unknown kind`)
- Record for another engine adds no import: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`other engine`)
- Invalid cut offset excludes the import: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`malformed cut piece`)
- Written file without a hash excludes the import: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`written file missing hash`)
- Missing `renamed` field excludes the import: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`missing renamed`)
- Numeric `cut_to` excludes the import: `src/home_files/open_imports_tests.rs::open_imports_keeps_the_imports_no_later_restore_closes` (`numeric cut_to`)

## open_looked
- Opening the regular file seen at lookup preserves its bytes: `src/home_files/integration/open_looked_tests.rs::open_looked_reads_the_regular_file`
- Replacement regular file is refused even with identical contents: `src/home_files/integration/open_looked_tests.rs::open_looked_refuses_a_replacement_regular_file` (cfg(unix))
- Junction substituted after lookup is refused: `src/home_files/integration/open_looked_tests.rs::open_looked_refuses_a_replacement_junction` (cfg(windows))

## open_record
- Open the record path for reading and return its text through read_record_text: `src/app/integration/read_record_text_tests.rs::an_unchanged_open_returns_the_text`

## outside_copy_next
- Name bin folder to run external uninstaller from: `src/app/outside_copy_next_tests.rs::it_names_the_bin_folder_to_copy_cctao_exe_out_of`

## overrides_in_force
- No settings from the rule file or the user config give an empty list: `src/app/overrides_in_force_tests.rs::overrides_in_force` (`none`)
- Each rule file setting is listed with the rule file path: `src/app/overrides_in_force_tests.rs::overrides_in_force` (`rule only`)
- Each trusted user config setting is listed with `<home>/.config/cctao/config.toml`: `src/app/overrides_in_force_tests.rs::overrides_in_force` (`config only`)
- Rule file and user config settings are both listed, the rule file's first: `src/app/overrides_in_force_tests.rs::overrides_in_force` (`both`)
- An untrusted config's settings are left out and the rule file's are kept: `src/app/overrides_in_force_tests.rs::overrides_in_force` (`untrusted config`)
- With no home the user config's settings are left out and the rule file's are kept: `src/app/overrides_in_force_tests.rs::overrides_in_force` (`no home`)

## overrides_of
- An untrusted config with an overrides table gives `cctao: overrides in <config> not applied: <why>`: `src/app/overrides_of_tests.rs::overrides_of` (`untrusted table`)
- An untrusted config without the table or a bad config gives no overrides and no line: `src/app/overrides_of_tests.rs::overrides_of` (`untrusted no table`, `bad config`)
- A trusted config keeps valid settings and gives one escaped `cctao: <config>: <problem>` line per problem: `src/app/overrides_of_tests.rs::overrides_of` (`trusted`, `escaped`, `not a table`)

## params_lines
- Omit both empty params: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`CRLF kept`)
- Write dotted ignore before dotted per_file_ignores when both have entries: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`appended after a file with comments and no last line ending`)
- Write only the populated per-file table: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a glob string written literal when it holds a backslash and no apostrophe, else basic`)
- Write only the populated ignore list on a new override: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a set's rule with no override gets one`)

## parse_args
- No arguments request help: `src/args/parse_args_tests.rs::no_arguments_is_help`
- `help` requests general help: `src/args/parse_args_tests.rs::each_help_form_is_help`
- `--help` requests general help: `src/args/parse_args_tests.rs::each_help_form_is_help`
- `-h` requests general help: `src/args/parse_args_tests.rs::each_help_form_is_help`
- Refuse a word after `help` and suggest running it alone: `src/args/parse_args_tests.rs::an_argument_after_help_is_refused`
- Refuse a word after `-h` and suggest running it alone: `src/args/parse_args_tests.rs::an_argument_after_help_is_refused`
- `--version` requests the version: `src/args/parse_args_tests.rs::version`
- Refuse `--json` after `--version`: `src/args/parse_args_tests.rs::an_argument_after_version_is_refused`
- Name the unknown command and point to help: `src/args/parse_args_tests.rs::an_unknown_command`
- Treat a leading `--json` as an unknown command: `src/args/parse_args_tests.rs::a_flag_before_the_command_is_an_unknown_command`
- Refuse a word after global `--help`: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`--help x`)
- Check help takes precedence over a missing rules path: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`check --rules --help`)
- Short check help ignores a following flag: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`check -h --json`)
- Repeated help still selects check help: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`check --help --help`)
- Rules help needs no base revision: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`rules --loosened --help`)
- Short rules help ignores an incomplete base flag: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`rules -h --base`)
- Baseline help ignores a following flag: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`baseline --help --json`)
- Short baseline help needs no subcommand: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`baseline -h`)
- A missing set name does not prevent baseline help: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`baseline test --set -h`)
- Install help ignores a missing target: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`install --help --target`)
- Short install help overrides an unsupported mode: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`install --mode mcp -h`)
- Uninstall help ignores a positional argument: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`uninstall now --help`)
- Short uninstall help ignores an extra flag: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`uninstall -h -y`)
- State help takes precedence over switching off: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`state off --help`)
- Short state help takes precedence over JSON: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`state -h --json`)
- Stats help takes precedence over JSON: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`stats --help --json`)
- Short stats help overrides an invalid period: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`stats --since x -h`)
- Import help needs no engine: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`import --help --dry-run`)
- Short import help takes precedence over restore: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`import ruff --restore -h`)
- Help for the help command ignores a preceding extra flag: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`help --json --help`)
- Short help for the help command ignores an unknown flag: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`help -h --bad`)
- Short help after `help` selects command help, not general help: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`help -h`)
- Version help selects the usage for `--version`: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`--version --help`)
- Short version help ignores a trailing word: `src/args/parse_args_tests.rs::command_help_precedes_argument_validation` (`--version -h x`)
- Dispatch rules with its file and JSON choice: `src/args/parse_args_tests.rs::rules_command`
- Dispatch check with its kind and path: `src/args/parse_args_tests.rs::check_command`
- Dispatch baseline test with its set and JSON choice: `src/args/parse_args_tests.rs::baseline_command`
- Pass through the missing baseline subcommand error: `src/args/parse_args_tests.rs::baseline_command`
- Refuse repeated baseline `--json`: `src/args/parse_args_tests.rs::baseline_command`
- Pass through the rules base error and its fix: `src/args/parse_args_tests.rs::sub_parser_errors_come_through` (`base without loosened`)
- Refuse repeated `--rules` even with different paths: `src/args/parse_args_tests.rs::a_flag_given_twice`
- Refuse repeated `--base` even with different revisions: `src/args/parse_args_tests.rs::a_flag_given_twice`
- Refuse repeated `--json` across a path: `src/args/parse_args_tests.rs::a_flag_given_twice`
- Refuse repeated `--added-lines`: `src/args/parse_args_tests.rs::a_flag_given_twice`
- Keep both occurrences of a repeated path: `src/args/parse_args_tests.rs::the_same_path_twice_is_not_a_repeated_flag`
- Dispatch install with its placement, target order and confirmation choice: `src/args/parse_args_tests.rs::install_command`
- Bare install uses default arguments: `src/args/parse_args_tests.rs::install_alone_is_install_with_no_flags`
- Pass through an unsupported install mode and its fix: `src/args/parse_args_tests.rs::install_errors_come_through`
- Refuse repeated `-y`: `src/args/parse_args_tests.rs::an_install_flag_given_twice`
- Bare uninstall selects uninstall: `src/args/parse_args_tests.rs::uninstall_command`
- Refuse `-y` after uninstall: `src/args/parse_args_tests.rs::an_argument_after_uninstall_is_refused`
- Bare state selects text display: `src/args/parse_args_tests.rs::state_command`
- State with `--json` selects JSON display: `src/args/parse_args_tests.rs::state_command`
- State with `off` selects disabling recording: `src/args/parse_args_tests.rs::state_command`
- Dispatch stats with a 12-hour period and JSON: `src/args/parse_args_tests.rs::stats_command`
- Refuse repeated `--since`: `src/args/parse_args_tests.rs::stats_command`
- Dispatch Ruff restore with a rules path: `src/args/parse_args_tests.rs::import_command`
- Refuse repeated `--dry-run`: `src/args/parse_args_tests.rs::import_command`
- An unknown command followed by help still fails: `src/args/parse_args_tests.rs::sub_parser_errors_come_through` (`unknown command before help`)
- A subcommand error takes precedence over a duplicated flag: `src/args/parse_args_tests.rs::sub_parser_errors_come_through` (`stats error before duplicate flag`)
- Of two duplicated flags, the one first given earliest is reported: `src/args/parse_args_tests.rs::sub_parser_errors_come_through` (`first occurrence among repeated flags`)

## parse_baseline_args
- Test defaults to text and no set: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test`)
- Select JSON without a set: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test --json`)
- Keep a versioned set name: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test --set house@1`)
- Keep an unvalidated set name after JSON: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test --json --set nosuch`)
- Keep the last set before duplicate checking: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test --set house@1 --set standard@1`)
- Missing subcommand suggests baseline test: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`[]`)
- Reject an unknown subcommand: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`run`)
- A flag cannot take the subcommand position: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`--json`)
- A final set flag needs a name and version: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test --set`)
- JSON cannot supply the set value: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test --set --json`)
- Reject an unknown flag after test: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test --rules t.toml`)
- Reject an equals sign joining flag and value: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test --set=house@1`)
- Reject a positional set name: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test house@1`)
- Reject a second subcommand: `src/args/parse_baseline_args_tests.rs::parse_baseline_args_rows` (`test test`)

## parse_check_args
- No arguments give text, no filters, no rules path, no base and no paths: `src/args/parse_check_args_tests.rs::nothing_is_the_default`
- Keep positional paths in order across flags: `src/args/parse_check_args_tests.rs::every_flag_and_paths_in_order`
- Take the rules file path: `src/args/parse_check_args_tests.rs::every_flag_and_paths_in_order`
- Accept a base revision without added-lines filtering: `src/args/parse_check_args_tests.rs::every_flag_and_paths_in_order`
- Select the security kind: `src/args/parse_check_args_tests.rs::every_flag_and_paths_in_order`
- Select JSON output: `src/args/parse_check_args_tests.rs::every_flag_and_paths_in_order`
- Select the quality kind: `src/args/parse_check_args_tests.rs::kind_quality`
- Reject an unknown kind and name both choices: `src/args/parse_check_args_tests.rs::a_bad_kind`
- A final rules flag needs a path: `src/args/parse_check_args_tests.rs::each_value_flag_needs_its_value`
- A base flag followed by JSON needs a revision: `src/args/parse_check_args_tests.rs::each_value_flag_needs_its_value`
- A final kind flag needs a kind: `src/args/parse_check_args_tests.rs::each_value_flag_needs_its_value`
- Reject an unknown flag after a path: `src/args/parse_check_args_tests.rs::an_unknown_flag_is_refused`
- Reject `--base=main` as an unknown flag: `src/args/parse_check_args_tests.rs::flag_equals_value_is_an_unknown_flag`
- Accept `--added-lines` after the base revision: `src/args/parse_check_args_tests.rs::added_lines_with_base`
- Accept `--added-lines` before the base flag: `src/args/parse_check_args_tests.rs::added_lines_with_base`
- Reject `--added-lines` without a base: `src/args/parse_check_args_tests.rs::added_lines_with_base`

## parse_import_args
- Bare Ruff selects import without a rules path: `src/args/parse_import_args_tests.rs::parse_import_args_rows` (`ruff`)
- Select dry run without a rules path: `src/args/parse_import_args_tests.rs::parse_import_args_rows` (`ruff --dry-run`)
- Keep the rules path after restore: `src/args/parse_import_args_tests.rs::parse_import_args_rows` (`ruff --restore --rules sub/tao.toml`)
- Keep the rules path before dry run: `src/args/parse_import_args_tests.rs::parse_import_args_rows` (`ruff --rules t.toml --dry-run`)
- A missing engine suggests importing Ruff: `src/args/parse_import_args_tests.rs::parse_import_args_rows` (`[]`)
- Reject another engine by name and suggest Ruff: `src/args/parse_import_args_tests.rs::parse_import_args_rows` (`swiftlint`)
- Reject dry run and restore together: `src/args/parse_import_args_tests.rs::parse_import_args_rows` (`ruff --dry-run --restore`)
- Reject an unknown flag after Ruff: `src/args/parse_import_args_tests.rs::parse_import_args_rows` (`ruff --json`)
- Reject a positional argument after Ruff: `src/args/parse_import_args_tests.rs::parse_import_args_rows` (`ruff src`)
- A final rules flag needs a path: `src/args/parse_import_args_tests.rs::parse_import_args_rows` (`ruff --rules`)

## parse_install_args
- Bare install uses the defaults: `src/args/parse_install_args_tests.rs::nothing_is_the_default`
- `--no-place` suppresses placement alongside the other flags: `src/args/parse_install_args_tests.rs::every_flag_together`
- `-y` sets confirmation alongside the other flags: `src/args/parse_install_args_tests.rs::every_flag_together`
- `--location local` selects local wiring: `src/args/parse_install_args_tests.rs::every_flag_together`
- `--target grok,claude` keeps both targets alongside the other flags: `src/args/parse_install_args_tests.rs::every_flag_together`
- Explicit skill mode leaves the defaults unchanged: `src/args/parse_install_args_tests.rs::mode_skill_alone_changes_nothing`
- Keep each target once in first occurrence order: `src/args/parse_install_args_tests.rs::a_target_list_is_kept_in_order_once_each`
- Report cursor as no longer offered: `src/args/parse_install_args_tests.rs::cursor_is_no_longer_offered`
- Name an unknown harness in a list: `src/args/parse_install_args_tests.rs::an_unknown_or_empty_target_name_is_refused_by_name`
- Reject an empty name between commas: `src/args/parse_install_args_tests.rs::an_unknown_or_empty_target_name_is_refused_by_name`
- Reject an empty target string: `src/args/parse_install_args_tests.rs::an_unknown_or_empty_target_name_is_refused_by_name`
- Reject a capitalized harness name: `src/args/parse_install_args_tests.rs::an_unknown_or_empty_target_name_is_refused_by_name`
- A final target flag needs a list: `src/args/parse_install_args_tests.rs::a_flag_without_its_value`
- A mode flag before `-y` needs a value: `src/args/parse_install_args_tests.rs::a_flag_without_its_value`
- A final location flag needs a value: `src/args/parse_install_args_tests.rs::a_flag_without_its_value`
- Reject MCP mode and suggest skill mode: `src/args/parse_install_args_tests.rs::a_mode_other_than_skill_is_refused_with_no_mcp`
- Reject global location and name the platform home variable in the fix: `src/args/parse_install_args_tests.rs::a_location_other_than_local_is_refused`
- Reject `--yes` rather than treating it as `-y`: `src/args/parse_install_args_tests.rs::an_unknown_flag_or_positional_is_refused`
- Reject `--json` for install: `src/args/parse_install_args_tests.rs::an_unknown_flag_or_positional_is_refused`
- Reject `--short-name` for install: `src/args/parse_install_args_tests.rs::an_unknown_flag_or_positional_is_refused`
- Reject a positional harness name: `src/args/parse_install_args_tests.rs::an_unknown_flag_or_positional_is_refused`
- Cursor is refused as no longer offered even after an earlier unknown harness: `src/args/parse_install_args_tests.rs::cursor_is_no_longer_offered` (`cursor after an unknown harness`)

## parse_record
- Empty record yields no entries: `src/install/plan/parse_record_tests.rs::record_text_reads_back_unchanged` (`vec![]`)
- Read absolute file and directory paths in line order: `src/install/plan/parse_record_tests.rs::reads_files_and_dirs_in_order`
- Keep spaces within paths: `src/install/plan/parse_record_tests.rs::a_path_with_spaces_is_kept_whole`
- Skip blank lines and missing or empty paths: `src/install/plan/parse_record_tests.rs::unknown_empty_and_relative_lines_are_skipped`
- Skip relative file and parent-relative directory paths: `src/install/plan/parse_record_tests.rs::unknown_empty_and_relative_lines_are_skipped`
- Skip unknown and uppercase tags: `src/install/plan/parse_record_tests.rs::unknown_empty_and_relative_lines_are_skipped`
- Ignore link entries between valid lines: `src/install/plan/parse_record_tests.rs::unknown_empty_and_relative_lines_are_skipped`
- Keep a repeated file only at its first position: `src/install/plan/parse_record_tests.rs::a_repeat_is_read_once`
- Read a final line without a newline: `src/install/plan/parse_record_tests.rs::a_last_line_without_newline_is_read`

## parse_rule_file_at
- Readable UTF-8 with an unknown top-level key returns the parser's problem with its line, column and key: `src/app/parse_rule_file_at_tests.rs::parse_rule_file_at_rows` (`unknown key`)
- Parse the text with the path's parent as folder: `src/app/parse_rule_file_at_tests.rs::parse_rule_file_at_rows` (`nested`)
- Bare filename uses current directory: `src/app/parse_rule_file_at_tests.rs::parse_rule_file_at_rows` (`bare`)
- Missing file is one problem at 0:0 with the read error: `src/app/parse_rule_file_at_tests.rs::parse_rule_file_at_rows` (`missing`)
- Text that is not UTF-8 is one problem at 0:0: `src/app/parse_rule_file_at_tests.rs::parse_rule_file_at_rows` (`not utf8`)
- Host's read error text: `src/app/integration/parse_rule_file_at_tests.rs::parse_rule_file_at_disk_rows` (`missing`, `invalid utf8`, `directory`, `permission denied`)

## parse_rules_args
- Bare rules uses the defaults: `src/args/parse_rules_args_tests.rs::nothing_is_the_default`
- Accept a rules path after JSON: `src/args/parse_rules_args_tests.rs::rules_and_json`
- A final rules flag needs a path: `src/args/parse_rules_args_tests.rs::rules_without_a_value`
- A rules flag before JSON needs a path: `src/args/parse_rules_args_tests.rs::rules_without_a_value`
- Reject a positional path: `src/args/parse_rules_args_tests.rs::a_positional_argument_is_refused`
- Reject the check-only kind flag: `src/args/parse_rules_args_tests.rs::check_flags_are_unknown_here`
- Reject an unknown flag: `src/args/parse_rules_args_tests.rs::an_unknown_flag_is_refused`
- Reject `--rules=t.toml` as an unknown flag: `src/args/parse_rules_args_tests.rs::flag_equals_value_is_an_unknown_flag`
- Accept a revision after loosened: `src/args/parse_rules_args_tests.rs::loosened_with_base_in_either_order` (`--loosened --base main`)
- Accept a revision before loosened: `src/args/parse_rules_args_tests.rs::loosened_with_base_in_either_order` (`--base main --loosened`)
- Accept JSON before the pair: `src/args/parse_rules_args_tests.rs::loosened_with_base_in_either_order` (`--json --base main --loosened`)
- Accept JSON between the flags: `src/args/parse_rules_args_tests.rs::loosened_with_base_in_either_order` (`--loosened --json --base main`)
- Loosened alone needs a base: `src/args/parse_rules_args_tests.rs::loosened_and_base_each_need_the_other` (`--loosened`)
- Other flags do not satisfy the base requirement: `src/args/parse_rules_args_tests.rs::loosened_and_base_each_need_the_other` (`--json --loosened --rules t.toml`)
- A base alone needs loosened: `src/args/parse_rules_args_tests.rs::loosened_and_base_each_need_the_other` (`--base main`)
- JSON does not satisfy the loosened requirement: `src/args/parse_rules_args_tests.rs::loosened_and_base_each_need_the_other` (`--base main --json`)
- A final base flag needs a revision: `src/args/parse_rules_args_tests.rs::loosened_and_base_each_need_the_other` (`--loosened --base`)
- Loosened cannot supply the revision: `src/args/parse_rules_args_tests.rs::loosened_and_base_each_need_the_other` (`--base --loosened`)

## parse_state_args
- No arguments show state as text: `src/args/parse_state_args_tests.rs::parse_state_args_forms` (`[]`)
- Show state as JSON: `src/args/parse_state_args_tests.rs::parse_state_args_forms` (`--json`)
- Select recording off: `src/args/parse_state_args_tests.rs::parse_state_args_forms` (`off`)
- Select recording on: `src/args/parse_state_args_tests.rs::parse_state_args_forms` (`on`)
- Reject an unknown word: `src/args/parse_state_args_tests.rs::parse_state_args_forms` (`of`)
- Reject an unknown flag: `src/args/parse_state_args_tests.rs::parse_state_args_forms` (`--text`)
- Reject JSON after a switch: `src/args/parse_state_args_tests.rs::parse_state_args_forms` (`off --json`)
- Reject a second switch: `src/args/parse_state_args_tests.rs::parse_state_args_forms` (`on off`)
- Reject a second JSON flag as an extra argument: `src/args/parse_state_args_tests.rs::parse_state_args_forms` (`--json --json`)

## parse_stats_args
- Default to seven days as text: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`nothing is 7 days as text`)
- Read 3d as three days: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`days`)
- Read 12h as twelve hours: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`hours`)
- Accept zero days: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`zero days is from now`)
- Accept zero hours: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`zero hours is from now`)
- Convert a calendar date to midnight UTC: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`a date is its 00:00 UTC`)
- Accept February 29 in 2024: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`a leap day`)
- JSON alone keeps the seven-day period: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`json alone`)
- Accept JSON after the period: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`since then json`)
- Accept JSON before the period: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`json then since`)
- Reject a week suffix: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`weeks`)
- Reject a unit without digits: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`no number`)
- Reject a signed count: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`a plus sign`)
- Reject digits without a unit: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`no unit`)
- Reject a day count whose seconds overflow u64: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`too many days for seconds`)
- Reject February 30: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`a date that does not exist`)
- Reject a timestamp in place of a date: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`a date with a time`)
- A final since flag needs a period: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`since last`)
- A following flag does not supply a period: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`since then a flag`)
- Reject an unknown flag: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`an unknown argument`)
- Reject a trailing positional argument: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`a word after json`)
- Reject an hour count too large to parse as u64: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`hour count exceeds u64`)
- Reject an hour count whose seconds overflow u64: `src/args/parse_stats_args_tests.rs::parse_stats_args_reads_the_period_and_json` (`too many hours for seconds`)

## parse_user_config
- In `[refusal_overrides]`, `true` sets the named setting: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`all settings`)
- `false` is the same as no key: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`false`, `empty table`)
- Each unknown key gives one problem, with keys escaped and sorted: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`bad key`, `sorted escaped problems`)
- Each non-boolean value gives one problem for its key: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`bad value`, `string value`, `table value`)
- A non-table keeps `state` and `savings_line` and gives `[refusal_overrides]: must be a table`: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`not a table`)
- Empty config leaves savings unset and state on: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`empty`)
- Comment alone keeps the defaults: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`comment only`)
- Explicit savings off is distinct from unset: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`savings_line false`)
- Explicit savings on leaves state on: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`savings_line true`)
- State off leaves savings unset: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`state false`)
- Both switches can be off: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`both`)
- Numeric savings value gets a boolean error naming the key: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`savings_line not bool`)
- String state gets a boolean error naming the key: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`state not bool`)
- State table is not a boolean: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`state table is not a bool`)
- Unknown key is named: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`unknown key`)
- Valid savings key does not excuse an unknown key: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`unknown beside a valid key`)
- Valid state does not excuse an unknown key: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`unknown beside state`)
- First unknown key in sorted order wins: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`first unknown in sorted order`)
- Newline in a quoted key is escaped: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state` (`newline in key escaped`)
- Invalid TOML gives a nonempty single-line error: `src/home_files/parse_user_config_tests.rs::parse_user_config_reads_savings_line_and_state`

## pick_commit
- Empty history not committed: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`no steps`)
- No holder not committed: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`no step holds it`)
- Return plain introducing index: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`the only step made it`)
- Skip carrier: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`made, then carried`)
- Last maker wins: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`made twice: the newest`)
- Ignore newer merge: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`a merge made it after a plain commit`)
- Only merge gives merge verdict: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`only a merge made it`)
- Held without maker gives merge verdict: `src/app/pick_commit_tests.rs::pick_commit_finds_the_newest_non_merge_step_that_made_it` (`held but made by none`)

## pick_escaped
- The install pick prompt's stderr escapes controls in a typed answer that is not a choice: `src/app/pick_escaped_tests.rs::pick_escaped_escapes_controls_in_invalid_answer`

## pick_harnesses
- Number detected harnesses from one in the prompt: `src/install/plan/pick_harnesses_tests.rs::the_prompt_numbers_the_detected_harnesses_from_one`
- Return a write failure with no prompt bytes written: `src/install/plan/pick_harnesses_tests.rs::prompt_write_or_flush_failure_is_returned` (`fail_write=true`)
- Return a flush failure after the full prompt: `src/install/plan/pick_harnesses_tests.rs::prompt_write_or_flush_failure_is_returned` (`fail_write=false`)
- Enter selects none: `src/install/plan/pick_harnesses_tests.rs::an_empty_answer_or_end_of_input_is_none`
- Whitespace alone selects none: `src/install/plan/pick_harnesses_tests.rs::an_empty_answer_or_end_of_input_is_none`
- End of input selects none: `src/install/plan/pick_harnesses_tests.rs::an_empty_answer_or_end_of_input_is_none`
- all selects every detection in order: `src/install/plan/pick_harnesses_tests.rs::all_is_every_detected_harness`
- Select numbered positions in answer order, trimming spaces: `src/install/plan/pick_harnesses_tests.rs::numbers_pick_by_position`
- Mix names and numbers without repeating a selection: `src/install/plan/pick_harnesses_tests.rs::names_and_numbers_mix_and_repeats_count_once`
- Name a number above the last choice and select none: `src/install/plan/pick_harnesses_tests.rs::a_bad_token_is_none_and_names_the_token` (`3`)
- Name zero and select none: `src/install/plan/pick_harnesses_tests.rs::a_bad_token_is_none_and_names_the_token` (`0`)
- An unknown name cancels an earlier valid choice: `src/install/plan/pick_harnesses_tests.rs::a_bad_token_is_none_and_names_the_token` (`1,vscode`)
- Reject a known but undetected harness by name: `src/install/plan/pick_harnesses_tests.rs::a_bad_token_is_none_and_names_the_token` (`codex`)
- A trailing comma reports an empty token and cancels the selection: `src/install/plan/pick_harnesses_tests.rs::a_bad_token_is_none_and_names_the_token` (`1,`)
- An unreadable answer wires no harness and writes nothing after the prompt: `src/install/plan/pick_harnesses_tests.rs::an_unreadable_answer_wires_nothing_without_a_note`
- Return a failure writing the invalid-token diagnostic after the full prompt: `src/install/plan/pick_harnesses_tests.rs::prompt_write_or_flush_failure_is_returned` (`invalid token write`)
- Output reaches the terminal through the escape: `src/app/pick_escaped_tests.rs::pick_escaped_escapes_controls_in_invalid_answer`

## pick_session
- Both variables absent give no session: `src/home_files/pick_session_tests.rs::pick_session_prefers_cctao_session_and_drops_names_that_are_not_plain` (`nothing set`)
- CCTAO_SESSION alone supplies the name: `src/home_files/pick_session_tests.rs::pick_session_prefers_cctao_session_and_drops_names_that_are_not_plain` (`CCTAO_SESSION alone`)
- CODETEAM_SESSION alone supplies the name: `src/home_files/pick_session_tests.rs::pick_session_prefers_cctao_session_and_drops_names_that_are_not_plain` (`CODETEAM_SESSION alone`)
- CCTAO_SESSION takes precedence: `src/home_files/pick_session_tests.rs::pick_session_prefers_cctao_session_and_drops_names_that_are_not_plain` (`CCTAO_SESSION wins`)
- Empty CCTAO_SESSION yields to CODETEAM_SESSION: `src/home_files/pick_session_tests.rs::pick_session_prefers_cctao_session_and_drops_names_that_are_not_plain` (`empty CCTAO_SESSION falls through`)
- Two empty values give no session: `src/home_files/pick_session_tests.rs::pick_session_prefers_cctao_session_and_drops_names_that_are_not_plain` (`both empty`)
- Colon in CODETEAM_SESSION gives no session: `src/home_files/pick_session_tests.rs::pick_session_prefers_cctao_session_and_drops_names_that_are_not_plain` (`CODETEAM_SESSION not plain`)
- Invalid nonempty CCTAO_SESSION blocks fallback: `src/home_files/pick_session_tests.rs::pick_session_prefers_cctao_session_and_drops_names_that_are_not_plain` (`CCTAO_SESSION not plain does not fall through`)
- Parent directory name gives no session: `src/home_files/pick_session_tests.rs::pick_session_prefers_cctao_session_and_drops_names_that_are_not_plain` (`CCTAO_SESSION with dots`)

## plain_session_name
- Empty name fails: `src/home_files/plain_session_name_tests.rs::plain_names` (`""`)
- Slash fails: `src/home_files/plain_session_name_tests.rs::plain_names` (`a/b`)
- Backslash fails: `src/home_files/plain_session_name_tests.rs::plain_names` (`a\b`)
- Colon fails: `src/home_files/plain_session_name_tests.rs::plain_names` (`a:b`)
- NUL fails: `src/home_files/plain_session_name_tests.rs::plain_names` (`a\0b`)
- Parent directory name fails: `src/home_files/plain_session_name_tests.rs::plain_names` (`..`)
- Embedded double dot fails: `src/home_files/plain_session_name_tests.rs::plain_names` (`a..b`)
- Hyphen passes: `src/home_files/plain_session_name_tests.rs::plain_names` (`test-session`)
- Single embedded dot passes: `src/home_files/plain_session_name_tests.rs::plain_names` (`a.b`)
- Letters and digits pass: `src/home_files/plain_session_name_tests.rs::plain_names` (`s1`)

## plan_import
- A dry run plans on a fake Files without the disk: `src/app/plan_import_tests.rs::plan_import_files_rows` (`dry run plans on the fake`)
- A rule file that is a symbolic link, a reparse point or a folder is refused: `src/app/plan_import_tests.rs::plan_import_files_rows` (`rule file a symbolic link`, `rule file a reparse point`, `rule file a folder`)
- A settings file that is a symbolic link or a reparse point is refused: `src/app/plan_import_tests.rs::plan_import_files_rows` (`settings a symbolic link`, `settings a reparse point`)
- tao-ruff.toml or the .old name already there, a dangling link included, is refused: `src/app/plan_import_tests.rs::plan_import_files_rows` (`tao-ruff.toml already there`, `tao-ruff.toml a dangling link`, `old name a dangling link`)
- A rule file that cannot be read is named: `src/app/plan_import_tests.rs::plan_import_files_rows` (`rule file missing`)
- Reject linked rule file: `src/app/integration/import_restore_tests.rs::import_refuses_symlinked_rule_file`
- Reject linked settings: `src/app/integration/import_restore_tests.rs::import_refuses_symlinked_pyproject`
- No in-repository settings refused: `src/app/integration/import_restore_tests.rs::import_refusals_leave_files_unchanged` (`above top`)
- Occupied backup refused: `src/app/integration/import_restore_tests.rs::import_refusals_leave_files_unchanged` (`old taken`)
- Refuse moving referenced config: `src/app/integration/import_restore_tests.rs::import_refusals_leave_files_unchanged` (`config names settings`)
- Reject conflicting settings: `src/app/integration/import_restore_tests.rs::import_refuses_other_settings_the_search_reaches_next`
- Include rejection cause: `src/app/integration/import_restore_tests.rs::rejected_settings_import_refuses_without_changes`
- Include unavailable ruff cause: `src/app/integration/import_restore_tests.rs::not_run_settings_import_refuses_without_changes`
- Parent settings produce kept config beside rules: `src/app/integration/import_restore_tests.rs::import_finds_parent_settings_and_preserves_other_config`
- Standalone gets .old: `src/app/integration/import_restore_tests.rs::import_and_restore_settings`
- Project tables get .ruff.old: `src/app/integration/import_restore_tests.rs::import_and_restore_settings`
- No kept config for selectors alone: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`selectors only`)
- Occupied kept config refused: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`occupied`)
- Malformed selector names key: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`selector type`)
- Conflicting rule id refused: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`id conflict`)
- Rule read failure identifies path: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`read rules`)
- Invalid edited TOML refused: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`edit rules`)
- An inline table given by the dotted key tool.ruff refused as given outside [tool.ruff] tables: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`inline`)
- Settings by dotted keys with no [tool.ruff] header refused as given outside [tool.ruff] tables: `src/app/integration/plan_import_tests.rs::plan_boundaries` (`dotted`)
- Kept datetimes of every form, NaN, infinity and a quoted key write back as TOML: `src/app/integration/plan_import_tests.rs::kept_values_write_back_as_toml`

## plan_import_rules
- Create lowercase ruff- ids in selector order and attach the supplied config: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`new rules take the entries they cover; the rest is not carried`)
- Carry only matching ignores and omit globs left with no matching codes: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`new rules take the entries they cover; the rest is not carried`)
- List uncovered ignores before uncovered glob and code pairs: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`new rules take the entries they cover; the rest is not carried`)
- Carry broader ignore and per-file prefixes for a narrower selector: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`a silencer broader than its selector, or ALL, is carried; one that does not overlap is not`)
- Carry an ALL silencer even for one specific check: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`a silencer broader than its selector, or ALL, is carried; one that does not overlap is not`)
- An ALL selector takes every silencer without a config when none was supplied: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`ALL covers every code`)
- Give matching own and baseline rules gains instead of creating duplicates: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`same check gains: own rule, a set's rule, none for a rule gaining nothing`)
- Omit a matching rule with nothing to gain: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`same check gains: own rule, a set's rule, none for a rule gaining nothing`)
- Leave the list of rules without config empty when no config was supplied: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`same check gains: own rule, a set's rule, none for a rule gaining nothing`)
- Give an unconfigured own rule config even when it gains no silencers: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`with a config file, own rules with no config of their own gain it; the rest are named without it`)
- Keep another config and still add matching per-file ignores: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`with a config file, own rules with no config of their own gain it; the rest are named without it`)
- List baseline rules, differently configured rules and untouched rules without the new config in file order: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`with a config file, own rules with no config of their own gain it; the rest are named without it`)
- Refuse an occupied generated id and name the rule to rename: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`a new id the rule file already holds`)
- Plan a new Ruff rule rather than a gain when the matching check belongs to Clippy: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`same check under clippy`)
- Reject a new id already held by a not-applicable rule: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`a not-applicable rule holds the new id`)
- Leave a rule already using the supplied config out of both gains and without_config: `src/ruff_import/settings/plan_import_rules_tests.rs::plan_import_rules_rows` (`matching config already set`)

## plan_install
- Plain install places the platform binary with no skills or note when bin is on PATH: `src/install/plan/plan_install_tests.rs::a_plain_install_places_the_binary`
- Skip a package-owned binary and name its prefix: `src/install/plan/plan_install_tests.rs::under_a_package_prefix_nothing_is_copied`
- A partial folder-name match does not block placement: `src/install/plan/plan_install_tests.rs::a_prefix_is_matched_by_whole_folders_only`
- --no-place suppresses the copy and explains why: `src/install/plan/plan_install_tests.rs::no_place_copies_nothing`
- Running the placed binary skips copying without a note: `src/install/plan/plan_install_tests.rs::running_the_placed_binary_copies_nothing`
- Default skill paths follow target order under home: `src/install/plan/plan_install_tests.rs::skills_go_under_home_or_under_the_project_with_local`
- Local skill paths start at the project: `src/install/plan/plan_install_tests.rs::skills_go_under_home_or_under_the_project_with_local`
- Suggest adding bin when PATH omits it: `src/install/plan/plan_install_tests.rs::a_bin_folder_off_path_is_noted` (`PATH without it`)
- Suggest adding bin when PATH is unset: `src/install/plan/plan_install_tests.rs::a_bin_folder_off_path_is_noted` (`PATH unset`)
- Different case with a trailing separator suppresses the PATH note only on Windows: `src/install/plan/plan_install_tests.rs::a_path_entry_in_other_case_with_a_trailing_separator_names_the_bin_folder_on_windows_only`
- With empty PATH and a package-owned executable give only the package note: `src/install/plan/plan_install_tests.rs::empty_path_with_a_package_owned_binary_gives_only_the_prefix_note`

## ports_of
- Ports read the supplied environment per command and lend the GitRepo they are given: `src/app/ports_of_tests.rs::ports_of_uses_the_supplied_environment_per_command`

## problem_line
- Path, line, column, problem and fix with two-space separators and no newline: `src/output/problem_line_tests.rs::file_line_col_then_what_and_fix_two_spaces_apart`
- Absent position prints 0:0: `src/output/problem_line_tests.rs::a_problem_with_no_position_prints_zero_zero`

## problems_json
- Keep file and ordered line, column, what and fix objects: `src/output/problems_json_tests.rs::problems_in_order_with_their_fields`
- No problems give empty array: `src/output/problems_json_tests.rs::no_problems_is_an_empty_list`
- ESC, NUL and CR in rule file path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/problems_json_tests.rs::outside_strings_escape_control_characters` (`esc in rule file path`, `nul in rule file path`, `cr in rule file path`)
- ESC, NUL and CR in problem what are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/problems_json_tests.rs::outside_strings_escape_control_characters` (`esc in problem what`, `nul in problem what`, `cr in problem what`)
- ESC, NUL and CR in problem fix are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/problems_json_tests.rs::outside_strings_escape_control_characters` (`esc in problem fix`, `nul in problem fix`, `cr in problem fix`)

## push_new
- Skip a code already present and append a new one after existing codes: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`union into a one-line params.ignore, comment kept`)
- Keep first-seen order when combining top-level and lint lists: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`every key, top level before lint, first seen once`)

## put_back_ruff_tables
- Restore two pieces at their byte offsets without messages: `src/ruff_import/pyproject/put_back_ruff_tables_tests.rs::put_back_ruff_tables_rows` (`exact`)
- Place each piece after its predecessor but before the next header’s comments and report both placements in order: `src/ruff_import/pyproject/put_back_ruff_tables_tests.rs::put_back_ruff_tables_rows` (`changed: after the preceding tables`)
- With no predecessor insert after top-level keys but before the first table’s comments and report the position: `src/ruff_import/pyproject/put_back_ruff_tables_tests.rs::put_back_ruff_tables_rows` (`changed: before the first table`)
- Supply a missing LF before appending and name the missing predecessor: `src/ruff_import/pyproject/put_back_ruff_tables_tests.rs::put_back_ruff_tables_rows` (`changed: at the end, the table gone`)
- Supply CRLF before the appended piece in a CRLF file: `src/ruff_import/pyproject/put_back_ruff_tables_tests.rs::put_back_ruff_tables_rows` (`changed: crlf ending added`)
- Supply a missing LF after a piece when another table follows: `src/ruff_import/pyproject/put_back_ruff_tables_tests.rs::put_back_ruff_tables_rows` (`changed: a piece without an ending put before text`)
- Exact restoration preserves a missing final newline: `src/ruff_import/pyproject/cut_ruff_tables_tests.rs::cut_then_exact_put_back_round_trips` (`[tool.ruff]\nline-length = 88`)
- Restoring by header preserves a table added after import: `src/app/integration/import_restore_tests.rs::restore_changed_pyproject_preserves_edit`
- Append a piece with no preceding header when the changed text has no tables and report its placement: `src/ruff_import/pyproject/put_back_ruff_tables_tests.rs::put_back_ruff_tables_rows` (`changed: no after and no table goes at the end`)
- Restore a piece after the last table and name that table in the placement message: `src/ruff_import/pyproject/put_back_ruff_tables_tests.rs::put_back_ruff_tables_rows` (`changed: after the last table`)
- Restore pieces supplied in reverse offset order exactly without placement messages: `src/ruff_import/pyproject/put_back_ruff_tables_tests.rs::put_back_ruff_tables_rows` (`exact: pieces given out of offset order`)

## put_config
- Insert config after the last key but before comments, blank lines and the params subtable: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`config alone: after the rule's last key line, before its comments and its [rule.params] table`)
- Terminate an unfinished last key before inserting config: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`config then params, after a last line with no ending`)

## put_param
- Insert dotted keys after the multiline array and before trailing comments and the next rule: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`own rule with no params: lines after its last key`)
- Replace a dotted value in place without changing spaces or the trailing comment: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`union into a one-line params.ignore, comment kept`)
- Replace an undotted value inside the params subtable and retain its comment: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a [rule.params] table: per glob union, then a new key in it`)
- Insert a missing key without a prefix in the existing subtable: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a [rule.params] table: per glob union, then a new key in it`)
- Add a dotted key to an override after its last assignment: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a set's rule with an override`)
- Reject inline params with the rule name and dotted-key remedy: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`inline params refused`)
- Reject a value spanning lines with the rule name and dotted-key remedy: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a value across lines refused`)
- Insert an unprefixed ignore key immediately after an empty params table header: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`empty params table`)
- End the last id line before inserting a dotted param without a config gain: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`params alone after an unterminated id line`)

## put_tables_back
- A matching hash restores the cut text and prints only the restoration line: `src/app/put_tables_back_tests.rs::put_tables_back_rows` (`matching hash`)
- A changed hash restores the table and prints its placement after the restoration line: `src/app/put_tables_back_tests.rs::put_tables_back_rows` (`changed hash`)
- Rewrite pyproject.toml with the mode read_info gives for it: `src/app/put_tables_back_tests.rs::put_tables_back_rows` (`matching hash`, `changed hash`)
- A failed file write returns an error, preserves pyproject.toml and prints nothing: `src/app/put_tables_back_tests.rs::put_tables_back_rows`
- A failed output write still returns success and restores [tool.ruff] before [project]: `src/app/put_tables_back_tests.rs::put_tables_back_rows`
- Cut file gone after preflight names path with NotFound: `src/app/put_tables_back_tests.rs::put_tables_back_rows` (`gone`)
- Cut file reread fails after preflight: `src/app/put_tables_back_tests.rs::put_tables_back_rows` (`unreadable`)
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## read_base_rule_file
- Resolve revision in rule folder and parse named blob: `src/app/read_base_rule_file_tests.rs::loosened_base_is_asked_of_git_in_the_folder_and_parsed`
- Reject leading dash before git: `src/app/read_base_rule_file_tests.rs::a_rule_file_name_starting_with_a_dash_is_refused_before_git_is_asked`
- Refuse non-UTF-8 name with --loosened remedy: `src/app/integration/approval_check_of_tests.rs::invalid_rule_names` (cfg(unix))
- Unknown revision refused: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rev names nothing`)
- Propagate resolution failure: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rev_parse git error`)
- Propagate blob failure: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`blob_at git error`)
- Missing base file refused: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`blob missing`)
- Refuse invalid bytes with --loosened remedy: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`not UTF-8`)
- Label base problems with revision: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`base problems`)
- Bare filename uses current directory: `src/app/integration/read_base_rule_file_tests.rs::conditions_bare_base_path`

## read_history
- An absent commit blob leaves the step's file absent without losing its parent's file: `src/app/read_history_tests.rs::read_history_missing_blob_rows` (`step blob absent`)
- An absent parent blob leaves the step's parent file absent without losing its own file: `src/app/read_history_tests.rs::read_history_missing_blob_rows` (`parent blob absent`)
- Equal endpoints give no steps: `src/app/integration/read_history_tests.rs::history_keeps_steps_without_parseable_files`
- A missing parent file leaves the current file usable: `src/app/integration/read_history_tests.rs::history_keeps_steps_without_parseable_files` (`missing parent`)
- Invalid UTF-8 produces no current file but keeps the valid parent: `src/app/integration/read_history_tests.rs::history_keeps_steps_without_parseable_files` (`invalid utf8`)
- Invalid TOML schema produces no file: `src/app/integration/read_history_tests.rs::history_keeps_steps_without_parseable_files` (`invalid rule file`)
- A plain step names its sole parent, id, author and email: `src/app/integration/read_history_tests.rs::history_keeps_steps_without_parseable_files` (`missing parent`)
- Successive changes keep their own author and commit: `tests/world/approvals_real.rs::separate_loosenings_name_their_own_commits`
- A merge does not take credit for the side branch change: `tests/world/approvals_real.rs::side_branch_exception_names_its_own_commit`
- Listing commits fails the comparison: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`commits since the base unreadable`)
- Root commit has no parent or parent file; not a merge: `src/app/integration/read_history_tests.rs::conditions_history_cache`
- Shared parent file is fetched once: `src/app/integration/read_history_tests.rs::conditions_history_cache`
- Commit detail error propagates: `src/app/integration/read_history_tests.rs::conditions_history_errors` (`details`)
- Invalid parent revision propagates: `src/app/integration/read_history_tests.rs::conditions_history_errors` (`bad-parent`)
- Parent blob error propagates: `src/app/integration/read_history_tests.rs::conditions_history_errors` (`parent blob`)
- Current blob error propagates: `src/app/integration/read_history_tests.rs::conditions_history_errors` (`current blob`)

## read_imports
- A record path that is a symbolic link is refused: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`symbolic link`) (cfg(unix))
- Missing record gives no imports: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`missing`)
- Non-UTF-8 record error names its path: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`invalid bytes`)
- Directory at the record is refused: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`directory`)
- Open record can be restored; closed record cannot be restored again: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`ruff.toml`)

## read_overrides
- An unset, empty or non-absolute home gives no overrides from the config the caller read: `src/app/read_overrides_tests.rs::read_overrides_without_home` (`unset`, `empty`, `relative`)

## read_record_text
- Missing record leaves nothing to remove: `tests/install/uninstall.rs::uninstall_without_record_succeeds_without_removing_anything`
- An open of the file looked at returns its text: `src/app/integration/read_record_text_tests.rs::an_unchanged_open_returns_the_text`
- Read an existing record including a manually appended file: `tests/install/uninstall.rs::uninstall_removes_recorded_legacy_cursor_skill`
- Refuse a symlink without acting on the target record: `tests/install/record.rs::a_symlink_at_the_record_path_is_refused_and_its_target_untouched` (cfg(unix))
- Refuse a junction by path as a reparse point on install and uninstall: `tests/install/record.rs::reparse_record_junction_is_refused_by_install_and_uninstall` (cfg(windows))
- Unix refuses a device or inode change between inspection and open: `src/app/integration/read_record_text_tests.rs::a_file_swapped_in_before_the_open_is_refused` (cfg(unix))
- Windows refuses an opened nonfile or reparse point after a plain initial inspection: `src/app/integration/read_record_text_tests.rs::a_directory_swapped_in_before_the_open_is_refused` (cfg(windows))
- A directory at the record path is refused as not a file and left untouched by both install and uninstall: `tests/install/record.rs::a_directory_at_the_record_path_is_refused_by_install_and_uninstall`
- Invalid UTF-8 record bytes make uninstall fail without removing anything: `tests/install/record.rs::non_utf8_record_stops_uninstall_without_removing_anything`
- Permission denied opening the record makes uninstall fail without removing anything: `tests/install/record.rs::record_open_denied_stops_uninstall_without_removing_anything` (cfg(unix))
- Permission denied inspecting the record makes install fail before placement: `tests/install/record.rs::record_metadata_denied_stops_install_before_placement` (cfg(unix))

## read_under_home
- Regular file returns its text including newlines: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`file`)
- Empty file reads successfully with zero lines: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record` (`empty`)
- Missing file returns None without creation: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`missing file`)
- Missing folder returns None without creation: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`missing folder`)
- Absent home returns None: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`no home`)
- Empty home returns None: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`empty home`)
- Invalid UTF-8 leaves the log unread: `src/app/integration/gather_log_facts_tests.rs::last_nonblank_record`
- Directory at the import record path cannot be read as a log: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`blocked`)
- Folder link returns None: `src/home_files/integration/read_under_home_tests.rs::read_refuses_folder_link`
- Intermediate junction returns None: `src/home_files/integration/reparse_look_tests.rs::reparse_folder_is_refused_at_the_look` (cfg(windows))
- File link returns None: `src/home_files/integration/read_under_home_tests.rs::read_refuses_file_link` (cfg(unix))
- Regular file in place of a folder returns None: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`file at folder`)
- Invalid UTF-8 returns None: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`not UTF-8`)
- Folder in place of the requested file returns None: `src/home_files/integration/read_under_home_tests.rs::read_regular_and_missing_without_creating` (`folder at file`)

## read_user_config
- Folder at the config path gives a nonempty single-line error: `src/home_files/integration/read_user_config_tests.rs::read_user_config_reads_the_file_under_home_and_never_changes_it` (`folder at config path`)
- Absent home gives defaults: `src/home_files/read_user_config_tests.rs::read_user_config_without_a_home_folder_gives_the_defaults` (`absent`)
- Empty home gives defaults: `src/home_files/read_user_config_tests.rs::read_user_config_without_a_home_folder_gives_the_defaults` (`empty`)
- Missing config gives defaults: `src/home_files/integration/read_user_config_tests.rs::read_user_config_reads_the_file_under_home_and_never_changes_it` (`missing file`)
- Savings off is read without changing the file: `src/home_files/integration/read_user_config_tests.rs::read_user_config_reads_the_file_under_home_and_never_changes_it` (`savings line off`)
- State off is read without changing the file: `src/home_files/integration/read_user_config_tests.rs::read_user_config_reads_the_file_under_home_and_never_changes_it` (`state off`)
- Linked config turns recording off without changing link or target: `src/app/integration/state_link_check_tests.rs::linked_config_controls_checks_and_state_show` (`off`) (cfg(unix))
- Unknown key is named and the file stays intact: `src/home_files/integration/read_user_config_tests.rs::read_user_config_reads_the_file_under_home_and_never_changes_it` (`unknown key`)
- Invalid TOML gives a single-line error and leaves bytes intact: `src/home_files/integration/read_user_config_tests.rs::read_user_config_reads_the_file_under_home_and_never_changes_it` (`not TOML`)
- Invalid UTF-8 gives a single-line error and leaves bytes intact: `src/home_files/integration/read_user_config_tests.rs::read_user_config_reads_the_file_under_home_and_never_changes_it` (`not UTF-8`)

## rebase_kept_paths
- Preserve every setting in the same folder: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`0 folders up changes nothing`)
- Prefix relative path strings and src list items even without a slash: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`1 folder up`)
- Strip leading ./ before prefixing relative paths and globs: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`1 folder up`)
- Rebase relative exclusion globs at top level and under lint: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`1 folder up`)
- Rebase relative per-file glob keys without changing their codes: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`1 folder up`)
- Leave absolute paths unchanged: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`1 folder up`)
- Leave basename globs unchanged: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`1 folder up`)
- Leave globs starting with ** unchanged: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`1 folder up`)
- Preserve selectors, ignores and unrelated settings: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`1 folder up`)
- Use two parent components for paths, exclusions and per-file globs: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`2 folders up`)
- Merge codes in first-seen order when two per-file globs rebase to the same path: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`two globs rebase to one path`)
- Rebase only string entries in a mixed src list: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`mixed src list`)
- Leave an integer src value unchanged: `src/ruff_import/settings/rebase_kept_paths_tests.rs::rebase_kept_paths_rows` (`integer src`)

## recheck_state_folders
- Refuse a file substituted before directory creation: `src/app/integration/state_swap_install_tests.rs::conditions_state_changes_before_directory_creation`
- Refuse a file substituted immediately after directory creation: `src/app/integration/state_swap_install_tests.rs::conditions_state_changes_immediately_after_directory_creation`
- Refuse a file substituted between reading the record and removing files: `src/app/integration/state_swap_uninstall_tests.rs::conditions_state_changes_between_reading_record_and_first_removal`
- Refuse a state link after placement before writing the record: `tests/install/state_folders.rs::state_race_install_link`
- Retain newly created folder identity to detect replacement after placement: `tests/install/state_folders.rs::state_race_install_other_folder` (cfg(unix))
- Refuse a replacement folder before removing the record: `tests/install/state_folders.rs::state_race_uninstall_running_other_folder` (cfg(unix))
- Refuse a state link after removing the running binary: `tests/install/state_folders.rs::state_race_uninstall_running_link`
- Refuse a state link after removing a nonrunning binary: `tests/install/state_folders.rs::state_race_uninstall_not_running_link`
- Return PermissionDenied when looking again at a known folder: `src/install/disk/recheck_state_folders_tests.rs::recheck_state_folders_returns_the_look_error`

## record_by_hand_next
- No remaining folders names just the record: `src/app/record_by_hand_next_tests.rs::record_and_remaining_folders_are_named_in_the_given_order` (`[]`)
- One remaining folder includes the empty-only instruction: `src/app/record_by_hand_next_tests.rs::record_and_remaining_folders_are_named_in_the_given_order` (`/h/.local`)
- Multiple folders follow the record in given order: `src/app/record_by_hand_next_tests.rs::record_and_remaining_folders_are_named_in_the_given_order` (`/h/.local/state/cctao, /h/.local`)

## record_text
- No entries give empty text: `src/install/plan/record_text_tests.rs::nothing_is_empty_text`
- Write one newline-terminated file or dir line per entry in order: `src/install/plan/record_text_tests.rs::files_and_dirs_one_per_line_in_order`
- Write repeated files and folders only at first occurrence: `src/install/plan/record_text_tests.rs::a_repeat_is_written_once_where_it_first_appears`
- Keep both kinds for the same path: `src/install/plan/record_text_tests.rs::the_same_path_as_file_and_dir_is_two_lines`
- Omit files with a newline: `src/install/plan/record_text_tests.rs::an_entry_whose_path_holds_a_newline_return_or_tab_is_not_written`
- Omit folders with a carriage return: `src/install/plan/record_text_tests.rs::an_entry_whose_path_holds_a_newline_return_or_tab_is_not_written`
- Omit files with a tab: `src/install/plan/record_text_tests.rs::an_entry_whose_path_holds_a_newline_return_or_tab_is_not_written`
- Omit non-UTF-8 file and directory paths without dropping neighbors: `src/install/plan/record_text_tests.rs::an_entry_whose_path_is_not_utf8_is_not_written`

## refusal
- Error names the refused path under HOME: `src/home_files/refusal_tests.rs::refusal_names_the_path_it_will_not_write_through`
- Error kind is Other: `src/home_files/refusal_tests.rs::refusal_names_the_path_it_will_not_write_through`

## RefusalOverrides::has
- Only the setting that is set gives true: `src/refusal_overrides/refusal_overrides_tests.rs::has` (`set`, `unset`, `other`)

## RefusalOverrides::in_force
- No settings set gives an empty list: `src/refusal_overrides/refusal_overrides_tests.rs::in_force` (`none`)
- Lists the settings set in name order: `src/refusal_overrides/refusal_overrides_tests.rs::in_force` (`records`, `reverse`)

## refused_folder_why
- A link or reparse point refusal names the folder and ends in ` (override: install_record_through_links)`: `src/install/plan/refused_folder_why_tests.rs::refused_folder_why_names_the_folder_and_what` (`symbolic link`, `reparse point`)
- A non-folder refusal names the path without an override ending: `src/install/plan/refused_folder_why_tests.rs::refused_folder_why_names_the_folder_and_what` (`not a folder`)

## regular_file_refusal
- Missing path is allowed: `src/app/integration/regular_file_refusal_tests.rs::refusal_names_the_obstruction` (`missing`)
- Regular file is allowed: `src/app/integration/regular_file_refusal_tests.rs::refusal_names_the_obstruction` (`plain`)
- Directory refusal names the path: `src/app/integration/regular_file_refusal_tests.rs::refusal_names_the_obstruction` (`.`)
- A failed look other than missing names the path: `src/app/integration/regular_file_refusal_tests.rs::refusal_names_the_obstruction` (`plain/child`)
- Link refusal leaves the target alone: `src/app/integration/import_restore_tests.rs::import_refuses_symlinked_rule_file`
- A directory junction is named as a reparse point: `src/app/integration/regular_file_refusal_tests.rs::refusal_names_a_directory_junction_as_a_reparse_point` (cfg(windows))

## remove_running_binary
- Remove a deletable binary and report its path exactly once: `tests/install/uninstall.rs::uninstall_run_by_the_placed_binary_removes_it_once`
- Removing the actual running executable reports its removal: `tests/validation/install_temp_home.rs::install_y_places_cctao_and_the_skill_and_uninstall_removes_them` (cfg(unix))
- Report the running executable moved to a temporary cctao-uninstalled-<pid>-<n>.exe and leave its original path absent: `tests/validation/install_temp_home.rs::install_y_places_cctao_and_the_skill_and_uninstall_removes_them` (cfg(windows))
- A file blocking lookup of the binary causes failure and keeps the record: `src/app/integration/run_uninstall_tests.rs::conditions_running_binary_error` (cfg(unix))
- A locked binary that cannot be deleted or moved remains with its record and prompts an outside copy: `src/app/integration/run_uninstall_tests.rs::conditions_running_binary_error` (cfg(windows))
- A missing placed binary is skipped without a removal line: `tests/install/uninstall.rs::uninstall_skips_a_missing_running_binary_or_directory` (`missing`)
- A directory at the placed binary path is kept without a removal line: `tests/install/uninstall.rs::uninstall_skips_a_missing_running_binary_or_directory` (`directory`)
- A symlink at the placed binary path is removed exactly once and its target survives: `tests/install/uninstall.rs::uninstall_removes_only_the_link_at_the_binary_path` (`running binary`) (cfg(unix))
- Failed deletion propagates the permission error and leaves the binary and record: `tests/install/uninstall.rs::uninstall_reports_permission_errors_and_keeps_the_record` (`running binary`) (cfg(unix))
- A running image moves to temporary name zero and reports the destination and deletion instruction: `tests/install/uninstall.rs::uninstall_moves_the_running_image_to_the_first_free_temp_name` (`free`) (cfg(windows))
- An occupied temporary name zero is preserved and the running image moves to name one: `tests/install/uninstall.rs::uninstall_moves_the_running_image_to_the_first_free_temp_name` (`occupied`) (cfg(windows))
- A failed lookup of a temporary name is returned, the binary kept and no line written: `src/app/integration/remove_running_binary_tests.rs::a_failed_temp_name_lookup_is_returned` (cfg(windows))
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## report_engines
- Empty input produces no entries: `src/app/report_engines_tests.rs::report_engines_tested_rows`
- Newer version is untested: `src/app/report_engines_tests.rs::report_engines_tested_rows` (`0.18.0`)
- Older version is untested: `src/app/report_engines_tests.rs::report_engines_tested_rows` (`0.16.0`)
- Tested line is marked tested: `src/app/report_engines_tests.rs::report_engines_tested_rows` (`0.17.4`)
- Unreadable version is untested: `src/app/report_engines_tests.rs::report_engines_tested_rows` (`None`)
- Unavailable engine omitted: `src/app/report_engines_tests.rs::an_engine_not_found_here_is_left_out`
- No version probe means no entry: `src/app/report_engines_tests.rs::tessera_is_left_out_even_when_found_as_it_has_no_version_probe`
- Retained engines stay in input order: `src/app/report_engines_tests.rs::the_first_use_order_is_kept`

## report_to
- Both stdout and stderr escape controls and keep LF: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`
- Writing after a successful flush causes a second flush at the end: `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure` (`write after flush`)
- A successful final flush by the body is not repeated: `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure` (`ends with flush`)
- A complete write keeps the body’s exit 1 and leaves stderr empty: `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure` (`success`)
- A partial write keeps the prefix, reports the cause and replaces exit 0 with 2: `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure` (`short`)
- Report a failed write even when the body already returns 2: `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure` (`already error`)
- A zero-byte write gives exit 2 and a whole-buffer error: `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure` (`write zero`)
- Do not forward later writes after the first failure: `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure` (`write zero`)
- A failed final flush gives exit 2 and reports the cause despite complete output: `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure` (`flush`)
- Simultaneous stdout and stderr failures replace exit 1 with 2: `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure`
- Keep the body’s usage diagnostic before the output failure: `src/app/run_check_tests.rs::json_usage_error_reports_output_failure_after_usage`

## resolve_base
- No base skips git: `src/app/resolve_base_tests.rs::no_base_calls_nothing_and_is_none`
- Resolve from rule file parent and return top with commit: `src/app/resolve_base_tests.rs::a_resolved_base_is_the_top_and_the_commit`
- Outside a working copy names the rule file: `src/app/resolve_base_tests.rs::no_repository_names_the_rule_file`
- Bare name uses dot; top failure preserves git error: `src/app/resolve_base_tests.rs::a_git_failure_finding_the_top_keeps_the_git_error`
- Unresolved revision gives usage guidance: `src/app/resolve_base_tests.rs::a_rev_naming_no_commit_is_a_usage_error`
- Resolution error names revision and git failure: `src/app/resolve_base_tests.rs::a_git_failure_resolving_the_rev_is_a_usage_error`

## restore_between_files
- Two bare names leave no intervening files: `src/app/restore_between_files_tests.rs::restore_between_files_rows` (`bare rule file and bare settings file are both in .`)
- An unrelated settings folder gives no files: `src/app/restore_between_files_tests.rs::restore_between_files_rows` (`bare rule file, settings elsewhere`)
- List .ruff.toml, ruff.toml and pyproject.toml in that order in the rule folder only: `src/app/restore_between_files_tests.rs::restore_between_files_rows` (`rule file one folder below the settings`)
- Include a new ruff.toml in an intermediate folder: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`middle folder`)
- Include a new .ruff.toml beside the rule file: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`rule folder`)
- Include an intermediate pyproject.toml with Ruff settings: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`middle pyproject`)
- Ignore an intermediate pyproject.toml with no Ruff settings: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`pyproject without ruff`)

## restore_facts_of
- Missing original detected: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`missing old`)
- Replacement settings detected: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`new ruff`)
- Higher priority sibling detected: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`new .ruff.toml`)
- Cut settings also check for a sibling: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`cut, new ruff.toml`)
- Directory is not a settings file: `src/app/integration/import_restore_tests.rs::restore_goes_ahead_past_a_folder_at_a_higher_settings_name`
- Settings in intervening folder detected: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`middle folder`)
- Settings beside rules detected: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`rule folder`)
- Intervening pyproject with Ruff detected: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`middle pyproject`)
- Unrelated intervening pyproject ignored: `src/app/integration/import_restore_tests.rs::restore_refuses_settings_made_between_the_folders` (`pyproject without ruff`)
- Cut file link refused, named, and nothing changed: `src/app/integration/import_restore_tests.rs::restore_refuses_symlinked_pyproject`
- Cut file text read with intervening edits: `src/app/integration/import_restore_tests.rs::restore_changed_pyproject_preserves_edit`
- Missing cut file blocks restore: `src/app/integration/restore_import_tests.rs::restore_handles_cut_read_and_cleanup_errors` (`missing`)
- Unreadable text blocks restore: `src/app/integration/restore_import_tests.rs::restore_handles_cut_read_and_cleanup_errors` (`invalid bytes`)

## restore_import
- A recorded tao-ruff.toml that is gone is left alone and nothing is said: `src/app/integration/restore_import_tests.rs::restore_is_silent_for_a_gone_ruff_config_and_names_an_unreadable_one` (`deleted`)
- A recorded tao-ruff.toml that cannot be read is kept and named with the read error: `src/app/integration/restore_import_tests.rs::restore_is_silent_for_a_gone_ruff_config_and_names_an_unreadable_one` (`directory`)
- Rename back, remove unchanged generated config, preserve rules and close: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`ruff.toml`)
- Unedited cut file restored exactly and backup removed: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`pyproject.toml`)
- Reinsert tables around later edits and report placement: `src/app/integration/import_restore_tests.rs::restore_changed_pyproject_preserves_edit`
- Changed generated config kept and named: `src/app/integration/import_restore_tests.rs::restore_keeps_changed_tao_ruff`
- Preflight failure changes nothing: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`new ruff`)
- Unrecorded config left alone: `src/app/integration/restore_import_tests.rs::restore_handles_cut_read_and_cleanup_errors` (`unrecorded config`)
- Cut backup removal error names backup: `src/app/integration/restore_import_tests.rs::restore_handles_cut_read_and_cleanup_errors` (`old directory`)
- Close failure names record after restore: `src/app/integration/restore_import_tests.rs::restore_handles_cut_read_and_cleanup_errors` (`blocked close`)
- Rename fails after preflight: `src/app/integration/restore_import_tests.rs::conditions_restore_read_only` (`rename`)
- Mode lookup or temporary replacement fails: `src/app/integration/restore_import_tests.rs::conditions_restore_read_only` (`replace`)
- Unchanged generated config removal fails: `src/app/integration/restore_import_tests.rs::conditions_restore_read_only` (`remove`)
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## restore_open_imports
- Missing record succeeds: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`missing`)
- Unreadable record stops restore: `src/app/integration/restore_import_tests.rs::unreadable_record_stops_restore` (`invalid bytes`)
- Restores open import: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`restore`)
- Unrelated pyproject untouched: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`restore with pyproject`)
- Gone project skipped and named: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`project gone`)
- Refusal names project and prevents uninstall: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`refused`)
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## restore_record_line
- One restore object records the folder, import time and distinct restore time without a trailing newline: `src/home_files/restore_record_line_tests.rs::restore_record_line_is_the_exact_json_line` (`/work/repo`)
- Quote in the folder is JSON-escaped: `src/home_files/restore_record_line_tests.rs::restore_record_line_is_the_exact_json_line` (`/work/a"b`)

## rfc3339_secs
- The start of 1970 UTC gives zero: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`epoch`)
- 2026-11-26 at 08:00 UTC gives 1795680000: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`non-midnight`)
- February 29 in 2000 gives 951782400 at midnight: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`leap day`)
- 2024-02-29 at 12:34:56 UTC gives 1709210096: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`leap day with a time`)
- December 31 at 23:59:59 in 2023 gives 1704067199: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`year-end second`)
- March 1 in 2100 gives 4107542400 at midnight: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`century without a leap day`)
- Reject February 29 in 2023: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`Feb 29 in a non-leap year`)
- Reject February 29 in 2100: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`Feb 29 in a century year`)
- Reject day 31 in a 30-day month: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`April 31`)
- Reject day zero: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`day 0`)
- Reject month 13: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`month 13`)
- Reject month zero: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`month 0`)
- Reject hour 24: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`hour 24`)
- Reject minute 60: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`minute 60`)
- Reject second 60: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`second 60`)
- Reject the second before the epoch: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`before 1970`)
- Reject a missing UTC suffix: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`no Z`)
- Reject an explicit zero offset: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`an offset`)
- Reject fractional seconds: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`fractional seconds`)
- Reject a sign in the month field: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`a sign in a field`)
- Reject a date without a time: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`a date alone`)
- Reject a wrong date separator at the right length: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`wrong date separator`)
- Reject a wrong date-time separator at the right length: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`wrong date-time separator`)
- Reject a wrong time separator at the right length: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`wrong time separator`)
- Reject a final byte other than Z at the right length: `src/rfc3339_secs_tests.rs::rfc3339_secs_reads_the_utc_second` (`wrong final byte`)

## ruff_config_naming
- A leading `..` without a preceding named folder is kept, so a parent config differs from a local one: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`leading .. distinguishes the parent from the relative root`)
- a rule naming the file: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`a rule naming the file`)
- a rule naming another file: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`a rule naming another file`)
- a rule with no config: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`a rule with no config`)
- ./ruff.toml counts: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`./ruff.toml counts`)
- sub/../ruff.toml counts: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`sub/../ruff.toml counts`)
- ../ruff.toml names the folder above: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`../ruff.toml names the folder above`)
- a file in a subfolder: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`a file in a subfolder`)
- another engine's config is not counted: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`another engine's config is not counted`)
- rules, then not-applicable rules: `src/app/ruff_config_naming_tests.rs::ruff_config_naming_lists_the_ruff_rules_whose_config_is_the_file` (`rules, then not-applicable rules`)

## ruff_files_there
- No folder returns no paths and makes no lookup: `src/app/ruff_files_there_tests.rs::ruff_files_there_rows` (`no folder`)
- Both regular settings files are returned in .ruff.toml then ruff.toml order: `src/app/ruff_files_there_tests.rs::ruff_files_there_rows` (`both regular`)
- Only ruff.toml is returned when .ruff.toml is absent: `src/app/ruff_files_there_tests.rs::ruff_files_there_rows` (`only ruff.toml`)
- A lookup error counts as absent without dropping the other regular file: `src/app/ruff_files_there_tests.rs::ruff_files_there_rows` (`lookup error`)
- pyproject.toml is never looked up: `src/app/ruff_files_there_tests.rs::ruff_files_there_rows` (`skip pyproject.toml`)

## ruff_not_read_at
- Unresolvable folder yields an empty report: `src/app/integration/ruff_not_read_at_tests.rs::missing_rule_folder_gives_no_settings_report_even_for_a_completed_run`
- Completed run names the unread file and that ruff reads only ruff.toml under --config: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_warns_with_config`
- Isolated run names unread file without passed config: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_warns_when_isolated`
- No completed run produces no warning: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_no_line_when_no_run_completed`
- Canonicalization failure after settings lookup falls back to joined paths: `src/app/integration/ruff_settings_fallback_tests.rs::conditions_ruff_fallbacks` (`missing top`)
- Unread settings enumeration failure defaults to empty: `src/app/integration/ruff_settings_fallback_tests.rs::conditions_ruff_fallbacks` (`not git`)
- With a nested rule file, the isolated-run warning names the unread settings relative to the repository: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_warns_nested_rule_folder`

## ruff_runs_failed
- ruff with findings: failed with the why, findings dropped: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`ruff with findings: failed with the why, findings dropped`)
- ruff clean: failed with the why: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`ruff clean: failed with the why`)
- another engine's findings: unchanged: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`another engine's findings: unchanged`)
- ruff failed: unchanged: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`ruff failed: unchanged`)
- ruff not available: unchanged: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`ruff not available: unchanged`)
- ruff with no files: unchanged: `src/app/ruff_runs_failed_tests.rs::ruff_runs_failed_rows` (`ruff with no files: unchanged`)

## ruff_settings_after
- later ruff.toml beside .ruff.toml: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`later ruff.toml beside .ruff.toml`)
- earlier .ruff.toml beside ruff.toml: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`earlier .ruff.toml beside ruff.toml`)
- pyproject with tool.ruff beside ruff.toml: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`pyproject with tool.ruff beside ruff.toml`)
- pyproject without tool.ruff beside ruff.toml: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`pyproject without tool.ruff beside ruff.toml`)
- unreadable pyproject beside ruff.toml: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`unreadable pyproject beside ruff.toml`)
- a file in a folder above: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`a file in a folder above`)
- a file above the top: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`a file above the top`)
- found at the top, nothing else: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`found at the top, nothing else`)
- found outside the top: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`found outside the top`)
- several, in search order: `src/app/ruff_settings_after_tests.rs::ruff_settings_after_rows` (`several, in search order`)

## ruff_settings_between
- rules folder is the settings folder: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`rules folder is the settings folder`)
- rules folder elsewhere: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`rules folder elsewhere`)
- ruff.toml in the rule file's own folder: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`ruff.toml in the rule file's own folder`)
- ruff.toml in a middle folder: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`ruff.toml in a middle folder`)
- pyproject.toml with tool.ruff: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`pyproject.toml with tool.ruff`)
- pyproject.toml without tool.ruff: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`pyproject.toml without tool.ruff`)
- pyproject.toml that cannot be read: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`pyproject.toml that cannot be read`)
- a file in the settings folder is not named: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`a file in the settings folder is not named`)
- several, nearest folder first, names in order: `src/app/ruff_settings_between_tests.rs::ruff_settings_between_rows` (`several, nearest folder first, names in order`)

## ruff_settings_bytes
- ruff.toml whole: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`ruff.toml whole`)
- .ruff.toml whole: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`.ruff.toml whole`)
- missing file: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`missing file`)
- pyproject without ruff: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`pyproject without ruff`)
- pyproject: the ruff tables joined: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`pyproject: the ruff tables joined`)
- pyproject that does not parse: whole: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`pyproject that does not parse: whole`)
- pyproject not UTF-8: whole: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`pyproject not UTF-8: whole`)
- a name only ending in pyproject.toml: `src/app/ruff_settings_bytes_tests.rs::ruff_settings_bytes_counts_what_holds_ruff_settings` (`a name only ending in pyproject.toml`)

## ruff_settings_loosenings
- Base read failure propagates: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule`
- ruff.toml changed: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`ruff.toml changed`)
- ruff.toml unchanged: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`ruff.toml unchanged`)
- no settings on either side: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`no settings on either side`)
- pyproject changed outside tool.ruff: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`pyproject changed outside tool.ruff`)
- pyproject changed inside tool.ruff: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`pyproject changed inside tool.ruff`)
- settings in a parent folder: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`settings in a parent folder`)
- a pyproject that does not parse counts whole: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`a pyproject that does not parse counts whole`)
- a nearer file now: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`a nearer file now`)
- moved to ruff.toml.old as an import does: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`moved to ruff.toml.old as an import does`)
- a non-ruff rule: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`a non-ruff rule`)
- a rule only in now: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`a rule only in now`)
- in now's order: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`in now's order`)
- already listed through its config: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`already listed through its config`)
- another file listed through its config: `src/app/ruff_settings_loosenings_tests.rs::ruff_settings_loosenings_lists_the_changed_project_settings_per_ruff_rule` (`another file listed through its config`)

## ruff_settings_search
- ruff.toml in the folder: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`ruff.toml in the folder`)
- .ruff.toml before ruff.toml and pyproject.toml: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`.ruff.toml before ruff.toml and pyproject.toml`)
- ruff.toml before pyproject.toml: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`ruff.toml before pyproject.toml`)
- pyproject.toml with a tool.ruff table: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`pyproject.toml with a tool.ruff table`)
- pyproject.toml without tool.ruff is skipped for the folder above: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`pyproject.toml without tool.ruff is skipped for the folder above`)
- pyproject.toml whose tool.ruff is not a table is skipped: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`pyproject.toml whose tool.ruff is not a table is skipped`)
- a parent folder under the top is found: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`a parent folder under the top is found`)
- the top from two folders down: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`the top from two folders down`)
- never above the top: nothing at or under it: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`never above the top: nothing at or under it`)
- a pyproject.toml that is not TOML stops the search: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`a pyproject.toml that is not TOML stops the search`)
- a pyproject.toml that is not UTF-8 stops the search: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_finds_the_first_settings_file_from_the_folder_up_to_the_top` (`a pyproject.toml that is not UTF-8 stops the search`)
- First read error stops the search: `src/app/ruff_settings_search_tests.rs::ruff_settings_search_ends_at_the_reads_error`

## ruff_settings_there
- ruff.toml there: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`ruff.toml there`)
- absent: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`absent`)
- pyproject.toml with tool.ruff: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`pyproject.toml with tool.ruff`)
- pyproject.toml without tool.ruff: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`pyproject.toml without tool.ruff`)
- pyproject.toml not TOML: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`pyproject.toml not TOML`)
- unreadable of any name, kept in order: `src/app/ruff_settings_there_tests.rs::ruff_settings_there_rows` (`unreadable of any name, kept in order`)

## ruff_table_or_unreadable
- Table accepted: `src/app/ruff_table_or_unreadable_tests.rs::ruff_table_or_unreadable_rows` (`a tool.ruff table`)
- Project alone rejected: `src/app/ruff_table_or_unreadable_tests.rs::ruff_table_or_unreadable_rows` (`[project] only`)
- Invalid encoding counts as unreadable: `src/app/ruff_table_or_unreadable_tests.rs::ruff_table_or_unreadable_rows` (`not UTF-8`)
- Parse failure counts as unreadable: `src/app/ruff_table_or_unreadable_tests.rs::ruff_table_or_unreadable_rows` (`not TOML`)
- Non-table does not qualify: `src/app/ruff_table_or_unreadable_tests.rs::ruff_table_or_unreadable_rows` (`tool.ruff not a table`)

## rule_availability_at
- A resolved folder returns Available when Ruff is on PATH: `src/app/integration/rule_availability_at_tests.rs::rule_availability_at_returns_available_for_ruff_on_path`
- Resolved folder returns the rule's availability: `src/app/integration/rule_availability_at_tests.rs::rule_availability_at_answers_without_a_path_lookup`
- Missing folder returns NotAvailable with the resolution error: `src/app/integration/rule_availability_at_tests.rs::rule_availability_at_answers_without_a_path_lookup`

## rule_counts
- order, engine names, absent and empty runs: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`order, engine names, absent and empty runs`)
- a watch rule's run has no count: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`a watch rule's run has no count`)
- shared run with a watch rule first: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`shared run with a watch rule first`)
- shared run of watch rules only: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`shared run of watch rules only`)
- no session counts every run with characters: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`no session counts every run with characters`)
- no session still leaves watch rules out: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`no session still leaves watch rules out`)
- recording off counts nothing, even in a session: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`recording off counts nothing, even in a session`)
- recording off with no session counts nothing and leaves watch rules out: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`recording off with no session counts nothing and leaves watch rules out`)
- Previously seen key suppressed: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`seen`)
- New key returned with its count: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`new`)
- Same-batch duplicate suppressed: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`duplicate`)
- Unkeyable run counted without a key: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`unkeyable`)
- Absent runs and watch rules never keyed: `src/app/rule_counts_tests.rs::counts_each_run_in_order_except_a_watch_rules` (`absent and watch`)

## rule_file_on_disk
- Read and parse a rule file from disk: `src/app/integration/rule_file_on_disk_tests.rs::rule_file_on_disk_rows`

## rule_file_pick
- no steps: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`no steps`)
- lowered by the only step: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered by the only step`)
- lowered, then carried: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered, then carried`)
- lowered, raised back, lowered again: the newest: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered, raised back, lowered again: the newest`)
- lowered to watch: another loosening: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered to watch: another loosening`)
- lowered in a merge: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered in a merge`)
- held with no rule file at the parent: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`held with no rule file at the parent`)
- lowered to watch, then raised to warning: held, made by none: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`lowered to watch, then raised to warning: held, made by none`)
- no rule file at the step: `src/app/rule_file_pick_tests.rs::rule_file_pick_finds_the_newest_plain_commit_whose_change_shows_it` (`no rule file at the step`)

## rules_json
- File order, rule identity, severity, check and scope fields: `src/output/rules_json_tests.rs::rules_exceptions_and_count_in_file_order`
- Active exceptions keep file order and count without expiry: `src/output/rules_json_tests.rs::rules_exceptions_and_count_in_file_order`
- Project Ruff marker true only for ruff-project: `src/output/rules_json_tests.rs::rules_project_settings_marker_rows`
- Empty lists have zero counts: `src/output/rules_json_tests.rs::an_empty_file_has_empty_lists_and_zero_in_force`
- Use serialized engine name: `src/output/rules_json_tests.rs::engine_takes_its_rule_file_name`
- Available has true and null reason: `src/output/rules_json_tests.rs::each_rule_carries_whether_its_engine_is_available_and_why_not`
- Unavailable has false and rule-specific reason: `src/output/rules_json_tests.rs::each_rule_carries_whether_its_engine_is_available_and_why_not`
- Outside kits keep order separately from kits: `src/output/rules_json_tests.rs::outside_kits_lists_the_rules_outside_kits_in_file_order`
- Keep supplied what: `src/output/rules_json_tests.rs::an_exception_without_what_has_no_what_key_and_one_with_what_keeps_it`
- Omit absent what: `src/output/rules_json_tests.rs::an_exception_without_what_has_no_what_key_and_one_with_what_keeps_it`
- Expired entries move out of active and carry expiry: `src/output/rules_json_tests.rs::an_expired_exception_moves_to_expired_with_its_expires_date`
- Report separate counts: `src/output/rules_json_tests.rs::an_expired_exception_moves_to_expired_with_its_expires_date`
- Count skipped rules and preserve their order, engines and reasons: `src/output/rules_json_tests.rs::not_applicable_lists_the_entries_in_the_given_order_with_their_count`
- ESC, NUL and CR in rule file are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in rule file`, `nul in rule file`, `cr in rule file`)
- ESC, NUL and CR in id are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in id`, `nul in id`, `cr in id`)
- ESC, NUL and CR in check are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in check`, `nul in check`, `cr in check`)
- ESC, NUL and CR in paths are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in paths`, `nul in paths`, `cr in paths`)
- ESC, NUL and CR in exclude are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in exclude`, `nul in exclude`, `cr in exclude`)
- ESC, NUL and CR in kits are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in kits`, `nul in kits`, `cr in kits`)
- ESC, NUL and CR in outside_kits are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in outside_kits`, `nul in outside_kits`, `cr in outside_kits`)
- ESC, NUL and CR in exception rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in exception rule`, `nul in exception rule`, `cr in exception rule`)
- ESC, NUL and CR in exception path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in exception path`, `nul in exception path`, `cr in exception path`)
- ESC, NUL and CR in what are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in what`, `nul in what`, `cr in what`)
- ESC, NUL and CR in reason are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in reason`, `nul in reason`, `cr in reason`)
- ESC, NUL and CR in approved are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in approved`, `nul in approved`, `cr in approved`)
- ESC, NUL and CR in availability why are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in availability why`, `nul in availability why`, `cr in availability why`)
- ESC, NUL and CR in not applicable rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in not applicable rule`, `nul in not applicable rule`, `cr in not applicable rule`)
- ESC, NUL and CR in not applicable why are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/rules_json_tests.rs::rules_json_escapes_control_characters` (`esc in not applicable why`, `nul in not applicable why`, `cr in not applicable why`)

## rules_not_applicable
- Unrelated flags and reasons omitted: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`nothing listed`)
- several, both kinds, in position order: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`several, both kinds, in position order`)
- an own no-file rule is left out: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`an own no-file rule is left out`)
- a flagged set-aside rule keeps its own reason: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`a flagged set-aside rule keeps its own reason`)
- the first flag for an id counts: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`the first flag for an id counts`)
- a set-aside rule with no reason, its id not tm-: `src/app/rules_not_applicable_tests.rs::rules_not_applicable_lists_set_aside_then_flagged_baseline_rules_in_rule_file_order` (`a set-aside rule with no reason, its id not tm-`)

## rules_text
- File order with path and rule count: `src/output/rules_text_tests.rs::rules_and_exceptions_in_file_order_with_scope_and_optional_what`
- Empty paths show all files: `src/output/rules_text_tests.rs::rules_and_exceptions_in_file_order_with_scope_and_optional_what`
- Join multiple paths: `src/output/rules_text_tests.rs::rules_and_exceptions_in_file_order_with_scope_and_optional_what`
- Join exclusions after paths: `src/output/rules_text_tests.rs::rules_and_exceptions_in_file_order_with_scope_and_optional_what`
- Show active exceptions with optional what and approval details: `src/output/rules_text_tests.rs::rules_and_exceptions_in_file_order_with_scope_and_optional_what`
- Empty file retains all zero headers: `src/output/rules_text_tests.rs::an_empty_file_prints_every_header_with_zero`
- Use rule-file engine spelling: `src/output/rules_text_tests.rs::engine_names_are_the_rule_file_names`
- Availability follows scope: `src/output/rules_text_tests.rs::each_rule_ends_with_its_engines_availability_after_the_scope`
- Unavailable includes reason: `src/output/rules_text_tests.rs::each_rule_ends_with_its_engines_availability_after_the_scope`
- Outside kits follow kits: `src/output/rules_text_tests.rs::outside_kits_follow_the_kits_and_show_alone_when_there_are_no_kits`
- Outside kits can stand alone: `src/output/rules_text_tests.rs::outside_kits_follow_the_kits_and_show_alone_when_there_are_no_kits`
- Kits alone omit outside kits: `src/output/rules_text_tests.rs::a_rule_with_kits_but_no_outside_kits_prints_no_outside_kits_part`
- Expired follow active with expiry and separate count: `src/output/rules_text_tests.rs::an_expired_exception_is_listed_after_the_ones_in_force_with_its_expires_date`
- Skipped section between rules and exceptions preserves order and reasons: `src/output/rules_text_tests.rs::not_applicable_prints_its_count_then_each_entry_in_the_given_order_between_the_rules_and_the_exceptions`
- Author approval ends report: `src/output/rules_text_tests.rs::the_approvals_line_comes_last_and_names_the_by_word_or_says_not_checked`
- Signature approval ends report: `src/output/rules_text_tests.rs::the_approvals_line_comes_last_and_names_the_by_word_or_says_not_checked`
- Absent approvals marked unchecked: `src/output/rules_text_tests.rs::the_approvals_line_comes_last_and_names_the_by_word_or_says_not_checked`
- Only project Ruff line carries marker: `src/output/rules_text_tests.rs::the_project_ruff_rule_line_ends_with_its_mark_and_no_other_line_does`

## RulesWorld::real
- Absent file reports one problem at line zero: `tests/world/rules_world_real.rs::read_of_a_missing_file_is_one_problem_at_line_zero`
- Returns native git top: `tests/world/rules_world_real.rs::toplevel_of_a_repository_is_native`
- Looking up the repository top for a missing folder returns an error: `tests/world/check_world_real.rs::toplevel_and_rev_parse_of_a_missing_folder_are_errors`
- Reads working bytes without decoding: `src/app/integration/run_loosened_tests.rs::loosened_needs_a_rule_file_before_it_reads_the_base`
- Missing working file gives no bytes: `src/app/integration/run_loosened_tests.rs::loosened_needs_a_rule_file_before_it_reads_the_base`
- Probes installed engine version for warnings: `tests/world/newer_engine_real.rs::rules_warns_once_for_newer_ruff_named_by_two_rules`
- Real no-file decisions reach listing: `tests/world/rules_not_applicable_real.rs::rules_not_applicable_matches_check_and_lists_literal_reasons`
- Revision, blob and history readers attribute committed changes: `tests/world/approvals_real.rs::separate_loosenings_name_their_own_commits`

## run
- A parse failure escapes controls in the usage error on stderr: `src/app/run_tests.rs::control_escape_parse_failure_on_stderr`
- `real_host` writes its usage error through the escaping stderr writer: `src/app/run_tests.rs::control_escape_real_host_error_on_stderr`
- Help and version output pass the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`
- Help writes usage and exits zero: `src/app/run_tests.rs::help_prints_the_usage_and_exits_0`
- No arguments selects help: `src/app/run_tests.rs::no_arguments_is_help`
- Command help prints only that command: `src/app/run_tests.rs::command_help_prints_only_its_usage_and_exits_0`
- Version includes workspace version and commit: `src/app/run_tests.rs::version_prints_cctao_the_workspace_version_and_the_commit`
- Parse failure exits two on stderr: `src/app/run_tests.rs::a_usage_error_goes_to_stderr_with_exit_2`
- Bad install arguments stop before host setup: `src/app/run_tests.rs::an_install_usage_error_exits_2_on_stderr_before_any_disk_step`
- Extra uninstall arguments stop before host setup: `src/app/run_tests.rs::an_argument_after_uninstall_exits_2_on_stderr_before_any_disk_step`
- Help and version exit two when writing stdout fails: `src/app/run_tests.rs::help_and_version_report_output_failures`
- Rules dispatch discovers repository file: `tests/validation/cli_cctao.rs::rules_discovers_repository_file_from_subfolder`
- A clean check exits zero: `tests/validation/cli_check.rs::clean_check_exits_zero` (cfg(unix))
- Baseline dispatch for comments@1 reports a JSON rule count equal to the length of the rules array: `tests/validation/baseline_test_cmd.rs::baseline_test_on_the_built_binary`
- Baseline dispatch runs a built-in case and it holds when ast-grep is on the PATH cctao gets: `tests/validation/baseline_test_cmd.rs::baseline_test_on_the_built_binary`
- Install dispatch places binary and skill: `tests/validation/install_temp_home.rs::install_y_places_cctao_and_the_skill_and_uninstall_removes_them`
- Uninstall dispatch removes installation: `tests/validation/install_temp_home.rs::install_y_places_cctao_and_the_skill_and_uninstall_removes_them`
- Import dispatch migrates settings: `tests/world/ruff_settings_proof_real.rs::ruff_settings_proof_import_preserves_findings`
- Install with no home exits 2, names the missing home and writes nothing to stdout: `src/app/run_tests.rs::a_command_needing_the_home_folder_exits_2_when_none_is_passed` (`install`)
- Uninstall with no home exits 2, names the missing home and writes nothing to stdout: `src/app/run_tests.rs::a_command_needing_the_home_folder_exits_2_when_none_is_passed` (`uninstall`)
- State dispatch uses the passed home: `src/app/integration/state_dispatch_tests.rs::state_dispatch_writes_config_under_the_passed_home`
- Stats dispatch uses the passed home and clock: `src/app/integration/stats_tests.rs::stats_dispatch_reads_the_passed_home_and_clock`
- Stats and state with a home that is not absolute exit 2 with the usage error `<VAR> is not absolute (<value>)` and print nothing on stdout: `src/app/run_tests.rs::relative_home_rejects_stats_and_state`
- Import ruff and import ruff --restore with a home that is not absolute exit 2 with the usage error and print nothing on stdout, before any read or write: `src/app/run_tests.rs::relative_home_rejects_import`

## run_baseline_test
- all hold: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`all hold`)
- one broken and one not available: broken wins: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`one broken and one not available: broken wins`)
- one broken and one not available, as JSON: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`one broken and one not available, as JSON`)
- one not available, none broken: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`one not available, none broken`)
- a set that cannot be read: every set read first, nothing run: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`a set that cannot be read: every set read first, nothing run`)
- a set that cannot be read, as JSON: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`a set that cannot be read, as JSON`)
- --set of an unknown set: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`--set of an unknown set`)
- a set that cannot be read with no problem: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`a set that cannot be read with no problem`)
- the default runs the ready sets only, in order: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`the default runs the ready sets only, in order`)
- --set of a not-ready set runs it: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`--set of a not-ready set runs it`)
- an only_with_base rule whose run on its case's base fails is broken, its change not run: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`an only_with_base rule whose run on its case's base fails is broken, its change not run`)
- each case runs with its own params over the rule's: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`each case runs with its own params over the rule's`)
- --set tests only that set: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`--set tests only that set`)
- a rule whose cases lack a required param is not applicable and is not run: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`a rule whose cases lack a required param is not applicable and is not run`)
- a rule whose cases lack a required param, as JSON: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`a rule whose cases lack a required param, as JSON`)
- broken beside a not-applicable rule: broken wins: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`broken beside a not-applicable rule: broken wins`)
- not available beside a not-applicable rule: exit 3 with both next parts: `src/app/run_baseline_test_tests.rs::run_baseline_test_rows` (`not available beside a not-applicable rule: exit 3 with both next parts`)
- Newer run warns once: `src/app/run_baseline_test_tests.rs::run_baseline_test_newer_engine_rows` (`0.18.0`)
- Tested run does not warn: `src/app/run_baseline_test_tests.rs::run_baseline_test_newer_engine_rows` (`0.17.4`)
- Older run warns: `src/app/run_baseline_test_tests.rs::run_baseline_test_newer_engine_rows` (`0.16.0`)
- Unreadable version warns: `src/app/run_baseline_test_tests.rs::run_baseline_test_newer_engine_rows` (`None, absent=false`)
- Missing engine does not warn about version: `src/app/run_baseline_test_tests.rs::run_baseline_test_newer_engine_rows` (`None, absent=true`)
- No cases means broken without running: `src/app/run_baseline_test_tests.rs::a_rule_with_no_cases_is_broken_and_runs_nothing`
- Version for engine with empty files and no raw count excluded: `src/app/integration/run_baseline_test_tests.rs::conditions_empty_files_version` (`no count`)
- An empty file list with a raw count of zero still gives the Ruff version warning: `src/app/integration/run_baseline_test_tests.rs::conditions_empty_files_version` (`zero count`)
- Each built-in comments@1 rule holds when the supplied runner returns its expected finding on the failing case: `tests/world/baseline_world_real.rs::real_comments_rules_run_both_cases`
- Text output passes the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_case
- held: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`held`)
- broken run: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`broken run`)
- not available, with the run's cause: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`not available, with the run's cause`)
- a name above the folder: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`a name above the folder`)
- an absolute name, after a file already written: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`an absolute name, after a file already written`)
- a failed write stops the case: `src/app/run_case_tests.rs::run_case_removes_the_folder_whatever_the_case_came_to` (`a failed write stops the case`)
- Creation failure skips run and cleanup: `src/app/run_case_tests.rs::a_folder_that_cannot_be_made_runs_and_removes_nothing`
- Cleanup failure warns without replacing verdict: `src/app/run_case_tests.rs::a_folder_that_cannot_be_removed_is_a_line_on_err_and_keeps_the_verdict`
- No matching rule run is broken: `src/app/integration/run_case_tests.rs::conditions_no_matching_run`
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_change_case
- A failed run after the change gives a broken verdict with its exit code and stderr: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a failed run after the change is judged with its exit code and stderr`)
- Missing repository top breaks the case before base id parsing: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`missing repository top`)
- failing: the base holds the passing files, run before the failing files are written and again after: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`failing: the base holds the passing files, run before the failing files are written and again after`)
- passing: the base is the empty folder, run before the passing files are written and again after: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`passing: the base is the empty folder, run before the passing files are written and again after`)
- a run on the base that failed is broken, and the change is not written: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a run on the base that failed is broken, and the change is not written`)
- a run on the base that is not available is broken: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a run on the base that is not available is broken`)
- a base run that holds no run of the rule: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a base run that holds no run of the rule`)
- a run after the change with no findings is judged as it is, with the run's cause: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a run after the change with no findings is judged as it is, with the run's cause`)
- a base that cannot be committed runs nothing: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a base that cannot be committed runs nothing`)
- a folder that cannot be made runs and removes nothing: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`a folder that cannot be made runs and removes nothing`)
- Invalid base id breaks comparison: `src/app/integration/run_change_case_tests.rs::run_change_case_rows` (`passing: the base is the empty folder, run before the passing files are written and again after`)
- Compare filters pre-existing findings: `tests/world/baseline_world_real.rs::run_baseline_test_keeps_only_findings_the_change_brings`
- A change case read through a symlinked case folder drops a finding already on the base and keeps only the finding the change brings: `tests/world/baseline_world_real.rs::run_baseline_test_keeps_caused_through_a_linked_case_folder` (Unix only)
- On every OS, a change case's folder and its `Repo::top` name the same folder (compared canonically, so git's `C:/...` form passes), and a finding already on the base is dropped while the one the change brings is kept: `tests/world/keep_caused_top_real.rs::run_baseline_test_keeps_caused_through_the_repository_top`
- On Windows the same holds when the case folder is given by its 8.3 short name; a volume with no short names fails this test, naming the folder, rather than skipping it: `tests/world/keep_caused_top_real.rs::run_baseline_test_keeps_caused_through_the_repository_top_by_short_name` (Windows only)
- Passing file write failure prevents base commit: `src/app/integration/run_change_case_tests.rs::conditions_change_failures` (`passing write`)
- Change write failure prevents second run: `src/app/integration/run_change_case_tests.rs::conditions_change_failures` (`change write`)
- Comparison error breaks verdict: `src/app/integration/run_change_case_tests.rs::conditions_change_failures` (`compare`)
- Removal error warns without replacing verdict: `src/app/integration/run_change_case_tests.rs::conditions_change_failures` (`cleanup`)
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_check
- Text output escapes controls in a finding's `what`: `src/app/run_check_tests.rs::control_escape_finding_text_and_json` (`text`)
- JSON contains no raw controls in a finding's `what` and parses back to the original string: `src/app/run_check_tests.rs::control_escape_finding_text_and_json` (`json`)
- The text report escapes the failed engine's stderr tail on stdout and leaves stderr empty: `src/app/run_check_tests.rs::control_escape_failed_engine_stderr`
- The base run gets report_to's escaped err through check_report, so the base-copy guard's cannot-remove line reaches stderr escaped: `src/app/integration/check_world_real_tests.rs::base_copy_cleanup_error_reaches_escaped_stderr` (through report_to and check_report)
- If a report write or flush fails at the start or partway through, `report_to` writes `cctao: cannot write the report: <error>` to stderr and returns exit 2. Nothing is appended after the failure: no savings log line, no session keys, no telemetry: `src/app/integration/run_check_home_tests.rs::failed_report_appends_neither_savings_nor_telemetry`, `src/app/run_check_tests.rs::json_usage_error_reports_output_failure_after_usage`, `src/app/report_to_tests.rs::report_to_reports_the_first_output_failure`
- Discovery failure gives usage error: `src/app/run_check_tests.rs::outside_a_repository_is_a_usage_error`
- Exit 0 with an uncertain entry ends the text with `next: nothing to fix in what was checked; the uncertain entries above were not checked clean`: `src/app/run_check_tests.rs::exit_0_with_an_uncertain_entry_names_it_in_the_next_line` (`text`)
- Exit 0 with an uncertain entry under `--json` gives `next` as `nothing to fix in what was checked; the entries in uncertain were not checked clean`: `src/app/run_check_tests.rs::exit_0_with_an_uncertain_entry_names_it_in_the_next_line` (`json`)
- Rule file problems exit two: `src/app/run_check_tests.rs::rule_file_problems_are_listed_with_exit_2`
- Outside path rejected: `src/app/run_check_tests.rs::a_path_outside_the_rule_files_folder_is_a_usage_error`
- Unresolved base stops before engines: `src/app/run_check_tests.rs::a_base_naming_no_commit_is_a_usage_error_before_any_engine_runs`
- No base leaves approvals unchecked: `src/app/run_check_tests.rs::the_approval_check_reaches_the_report_and_its_errors_are_exit_2` (`no base: now's by, nothing checked`)
- Resolved base passes approvals to comparison: `src/app/run_check_tests.rs::the_approval_check_reaches_the_report_and_its_errors_are_exit_2` (`a base: the seam's check as given, to the compared report`)
- Git approval error exits two: `src/app/run_check_tests.rs::the_approval_check_reaches_the_report_and_its_errors_are_exit_2` (`a base, git fails`)
- Base parse problems exit two: `src/app/run_check_tests.rs::the_approval_check_reaches_the_report_and_its_errors_are_exit_2` (`a base whose rule file has problems`)
- Kind limits run to matching rules: `src/app/run_check_tests.rs::kind_security_passes_only_the_security_rules_to_run_rules`
- Paths normalized under rule folder and outcomes forwarded: `src/app/run_check_tests.rs::paths_reach_run_rules_as_paths_under_the_folder_and_outcomes_reach_the_report`
- No-file reasons retain run order: `src/app/run_check_tests.rs::the_rules_with_no_files_reach_the_report_as_rule_and_why_in_run_order`
- Base commit reaches engine and selected report mode: `src/app/run_check_tests.rs::the_base_resolves_at_the_top_and_its_commit_reaches_the_run_and_the_report`
- no project selectors, nothing silenced, nothing unread: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`no project selectors, nothing silenced, nothing unread`)
- project folder cannot be resolved fails the completed ruff rule with the folder's why: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`project folder cannot be resolved`)
- an unreadable ruff project chain fails the completed ruff rules with its why and the other engines still run: `tests/world/ruff_settings_unreadable_real.rs::check_fails_ruff_on_unreadable_project_chain_and_runs_other_engine`
- ruff-project reaches the run: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`ruff-project reaches the run`)
- --kind security drops ruff-project, no ruff rule asks nothing of ruff: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`--kind security drops ruff-project; no ruff rule asks nothing of ruff`)
- the not-read line on err: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`the not-read line on err`)
- the count's entries reach settings_silenced: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`the count's entries reach settings_silenced`)
- a count that cannot be made fails the ruff rule with the why: `src/app/run_check_tests.rs::run_check_ruff_settings_rows` (`a count that cannot be made fails the ruff rule with the why`)
- Report failure becomes usage error: `src/app/run_check_tests.rs::a_report_that_cannot_be_built_is_a_usage_error`
- Newer version marked untested and warns on stderr: `src/app/run_check_tests.rs::run_check_newer_engine_rows` (`0.18.0`)
- Tested version stays quiet: `src/app/run_check_tests.rs::run_check_newer_engine_rows` (`0.17.4`)
- Failed base names added-lines alternative and exits five: `src/app/run_check_tests.rs::a_rule_failed_on_the_base_exits_5_and_names_added_lines_next`
- Clean text report exits zero with counts and next step: `src/app/run_check_tests.rs::a_clean_report_is_the_counts_then_nothing_to_do`
- Quality error names rule file and exits one: `src/app/run_check_tests.rs::a_quality_error_exits_1_and_names_the_rule_file`
- Unavailable engine gives install guidance and exit three: `src/app/run_check_tests.rs::an_absent_engine_exits_3_and_names_it`
- Security-only errors exit four: `tests/validation/cli_check.rs::security_error_alone_exits_four` (cfg(unix))
- Engine failure includes stderr tail and exits five: `src/app/run_check_tests.rs::a_failed_engine_exits_5_with_its_stderr_tail_between_the_counts_and_next`
- JSON report contains exit and next: `src/app/run_check_tests.rs::json_is_one_line_with_the_report_exit_and_next_at_the_top`
- A clippy build with 20 failed members keeps every member's first error line in the JSON stderr tail, counts the rest in one `+N more` line and exits five: `src/app/integration/check_clippy_20_members_tests.rs::check_json_of_a_clippy_build_with_20_failed_members_keeps_each_members_first_error`
- Causes yield per-rule guidance: `src/app/integration/run_check_not_available_tests.rs::mixed_unavailable_entries_each_get_their_own_next_step`
- Invalid config warns without changing report: `src/app/integration/run_check_home_tests.rs::json_unknown_config_key_warns_once_without_changing_the_report_or_exit`
- Zero runs do not create log: `src/app/integration/run_check_home_tests.rs::no_log_is_created_when_no_engine_ran`
- Savings use rule folder, not working directory: `src/app/integration/run_check_home_tests.rs::savings_log_names_rule_file_folder_not_cwd`
- New session keys appended once per distinct input: `src/app/integration/run_check_home_tests.rs::session_store_tracks_first_repeat_and_changed_file`
- No session logs null without a key store: `src/app/integration/run_check_home_tests.rs::no_session_counts_every_run_and_logs_null`
- Recording disabled skips logs, telemetry and keys but retains findings: `src/app/integration/state_switch_tests.rs::state_off_suppresses_recording_without_changing_findings_or_exit`
- Recording appends one telemetry line under root id: `src/app/integration/run_check_home_tests.rs::a_check_appends_one_telemetry_line_named_after_the_root_and_prints_the_same`
- Watch findings reach telemetry only: `src/app/integration/run_check_home_tests.rs::watch_finding_reaches_telemetry_but_not_output_or_savings`
- Base runs are excluded from savings and write no session key: `src/app/integration/run_check_savings_tests.rs::a_base_run_adds_no_savings_and_no_session_key`
- Savings switch affects text only: `src/app/integration/run_check_savings_tests.rs::the_switch_decides_the_line_and_never_the_count`
- A user rule with no files appears in covers_nothing in both formats and exits 6 with path guidance: `src/app/integration/run_check_covers_nothing_tests.rs::run_check_reports_rules_with_no_files` (`own-scripts`)
- A house rule with no files counts as not applicable with its reason and exits 0: `src/app/integration/run_check_covers_nothing_tests.rs::run_check_reports_rules_with_no_files` (`tm-house-shell`)
- Without a kind filter JSON lists and counts all not-applicable rules: `src/app/integration/run_check_kind_not_applicable_tests.rs::run_check_kind_not_applicable_filters_printed_list_and_count`
- A kind filter restricts both the JSON not-applicable list and its count: `src/app/integration/run_check_kind_not_applicable_tests.rs::run_check_kind_not_applicable_filters_printed_list_and_count`
- JSON includes a found engine even without a corresponding run, with null for its unreadable version: `src/app/integration/run_check_engines_tests.rs::json_prints_each_engine_with_its_version_or_null`
- JSON lists engines in first-use order and warns in that order for old or unreadable versions: `src/app/integration/run_check_engines_tests.rs::json_prints_the_engines_in_first_use_order`
- Text places engine versions immediately before counts and marks unreadable versions unknown and untested: `src/app/integration/run_check_engines_tests.rs::text_prints_the_engines_line_just_before_the_counts_line`
- An absent engine stays in JSON not_available but not engines: `src/app/integration/run_check_engines_tests.rs::json_leaves_an_absent_engine_out_of_engines_while_not_available_carries_it`
- Text omits an absent engine from the engines line without a version warning: `src/app/integration/run_check_engines_tests.rs::text_leaves_an_absent_engine_out_of_the_engines_line`
- An installed engine with an unknown check appears in both JSON engines and not_available on exit 3: `src/app/integration/run_check_engines_tests.rs::json_keeps_a_found_engine_whose_rule_check_it_does_not_know`
- An installed engine with an unknown check remains on the text engines line on exit 3: `src/app/integration/run_check_engines_tests.rs::text_keeps_a_found_engine_whose_rule_check_it_does_not_know`
- Engine metadata counts toward JSON output characters but not baseline, run count or counted entries: `src/app/integration/run_check_engines_tests.rs::engines_leave_the_baseline_runs_and_counted_alone_and_output_counts_the_printed_body`
- With no Cargo project JSON next directs the user to place the rule file inside the project rather than install Clippy: `src/app/integration/run_check_not_available_tests.rs::json_next_explains_clippy_without_a_cargo_project`
- With savings enabled a discovery error stops before engines and the clock, with empty stdout: `src/app/integration/run_check_savings_tests.rs::usage_error_prints_no_savings_line`
- With savings enabled rule file problems print without a savings line before any engine or clock call: `src/app/integration/run_check_savings_tests.rs::rule_file_problems_exit_without_a_savings_line`
- A usage error with a writable home creates no savings log: `src/app/integration/run_check_home_tests.rs::usage_error_creates_no_log`
- Report failure after counted runs emits neither text savings nor JSON saved: `src/app/integration/run_check_home_tests.rs::failed_report_after_counted_runs_has_no_savings_in_either_format`
- Report failure after counted runs writes neither log nor session keys: `src/app/integration/run_check_home_tests.rs::failed_report_after_counted_runs_has_no_savings_in_either_format`
- With no session JSON counts both measured runs in the baseline and keeps the unmeasured entry at zero: `src/app/integration/run_check_savings_tests.rs::no_session_counts_every_run`
- CCTAO_SESSION alone names the session in the log: `src/app/integration/run_check_home_tests.rs::cctao_session_alone_names_the_logged_session`
- CCTAO_SESSION overrides CODETEAM_SESSION for both key storage and logging: `src/app/integration/run_check_home_tests.rs::cctao_session_wins_for_keys_and_log`
- A linked key file leaves its target untouched and repeat checks count the run afresh: `src/app/integration/run_check_home_tests.rs::session_store_link_is_never_followed`
- A shared run with a watch rule counts and logs only the non-watch contribution: `src/app/integration/run_check_home_tests.rs::shared_watch_runs_are_excluded_from_savings` (`watch first, error second`)
- A watch-only shared run produces no savings line, counted entries or log: `src/app/integration/run_check_home_tests.rs::shared_watch_runs_are_excluded_from_savings` (`watch rules only`)
- Switching savings_line off in config preserves the entire JSON saved object: `src/app/integration/run_check_home_tests.rs::disabled_switch_leaves_the_entire_saved_object_unchanged`
- An unknown config key warns once in text mode and leaves the default savings line off: `src/app/integration/run_check_home_tests.rs::unknown_config_key_warns_once_and_keeps_the_default_line_off`
- Invalid TOML warns once with a reason and retains JSON saved after a run: `src/app/integration/run_check_home_tests.rs::json_invalid_toml_warns_once_when_an_engine_ran`
- An unknown config key still warns in JSON mode with zero engine runs: `src/app/integration/run_check_home_tests.rs::json_bad_config_warns_when_no_engine_ran`
- Linked config disabling recording suppresses state writes, text savings and JSON run counts: `src/app/integration/state_link_check_tests.rs::linked_config_controls_checks_and_state_show` (`off`)
- Linked config enabling recording allows state writes, text savings and JSON run counts: `src/app/integration/state_link_check_tests.rs::linked_config_controls_checks_and_state_show` (`on`)
- At the supplied log limit each new check rotates the previous log over the older copy: `src/app/integration/state_bound_tests.rs::state_bound_rotates_savings_and_replaces_the_older_file`
- A linked rotation destination leaves both the savings log and link target intact without failing the check: `src/app/integration/state_bound_tests.rs::state_bound_refuses_rotation_onto_a_link`
- An overfull key file restarts with just the current key at the supplied key limit: `src/app/integration/state_bound_tests.rs::state_bound_restarts_an_overfull_session_keys_file`
- A refused key append leaves idle sessions intact without failing the check: `src/app/integration/state_bound_tests.rs::state_bound_keeps_idle_keys_when_the_keys_append_is_refused`
- A successful key append removes idle peers but keeps recent peers and the current session even when idle: `src/app/integration/state_bound_tests.rs::state_bound_sweeps_only_other_idle_session_keys`
- With ruff on PATH, rule library and sample reach the JSON finding: `tests/validation/rule_library_sample.rs::a_rule_with_library_and_sample_carries_both_in_its_json_finding` (`use-lib: HouseLog, src/good.py`)
- With ruff on PATH, rule without library or sample gives null JSON fields: `tests/validation/rule_library_sample.rs::a_rule_with_library_and_sample_carries_both_in_its_json_finding` (`plain: both keys present, both null`)
- With ruff on PATH, text prints use/see line after the fix: `tests/validation/rule_library_sample.rs::a_rule_with_library_and_sample_prints_its_use_see_line_after_the_fix` (`  use: HouseLog; see src/good.py`)
- With ruff on PATH, a blank line immediately follows the fix for a rule without library or sample: `tests/validation/rule_library_sample.rs::a_rule_with_library_and_sample_prints_its_use_see_line_after_the_fix` (`plain: blank line after its fix`)
- The performance measure records `cctao check` times on macOS and fails only when it cannot measure; it runs only with `-- --ignored`: `tests/validation/perf_measure.rs::perf_measure_records_cctao_check_times_and_fails_only_when_it_cannot_measure`
- The measured fixture's rule file keeps one house rule and the three engine rules: `tests/validation/perf_measure/fixture_rules_tests.rs::fixture_rules_keep_one_house_rule_and_the_three_engine_rules`
- Own time is wall time less the engines' union and the wrapped calls times the control wrapper's median start-up, and a result below zero cannot be measured: `tests/validation/perf_measure/own_ms_tests.rs::own_ms_subtracts_union_and_per_call_start_up_within_wall_time`
- Each expected engine whose wrapper logged nothing in a run is reported, in fixture order: `tests/validation/perf_measure/unlogged_engines_tests.rs::unlogged_engines_reports_each_expected_program_that_logged_nothing_in_fixture_order`
- Each engine program except git is wrapped once: `tests/validation/perf_measure/engine_programs_tests.rs::engine_programs_lists_each_non_git_program_once`
- The programs for a set of engines leave out git and list each program once, in first-seen order: `tests/validation/perf_measure/engine_programs_tests.rs::engine_programs_of_skips_git_and_lists_each_program_once`
- The result line rounds milliseconds, separates engines and exits with commas, and carries the wrapper start-up (start_up_ms) with the lowest and highest control start-ups (start_up_lowest_ms, start_up_highest_ms), each to one decimal, and the wrapped-call counts (calls): `tests/validation/perf_measure/perf_line_display_tests.rs::writes_rounded_milliseconds_and_comma_separated_engines_and_exits`
- An engine the run's rules use that is not on PATH fails the run before anything is timed, naming it; it is never left out of the record: `tests/validation/perf_measure/absent_engines_tests.rs::absent_engines_reports_missing_programs_in_fixture_order`
- The Tao v1.2.0 clone requires every program its own rule file's rules in force use, baselines included and git skipped (v1.2.0's tao.toml gives ast-grep, cargo, ruff, swiftlint); a rule file that does not parse cannot be measured: `tests/validation/perf_measure/rule_file_programs_tests.rs::rule_file_programs_reads_the_engines_a_rule_file_names`
- Wrapper start-up per call is the control wrapper's wall time outside its logged interval (the same script around /usr/bin/true, in the fixture's clean environment): `tests/validation/perf_measure/start_up_ms_tests.rs::start_up_is_wall_time_outside_the_control_interval`
- The spread of the control start-ups is the lowest and highest sample, ties included: `tests/validation/perf_measure/start_up_spread_tests.rs::start_up_spread_gives_the_lowest_and_highest_sample`
- The wrapper script reads the clock before and after the real program and appends its interval to the engine log: `tests/validation/perf_measure/wrapper_script_tests.rs::wrapper_script_times_the_real_program_and_appends_its_interval`
- The generated fixture covers three languages and changes every tenth path: `tests/validation/perf_measure/generated_files_tests.rs::generated_files_cover_three_languages_and_change_every_tenth_path`
- Engine time counts each millisecond once, with engine names sorted and distinct: `tests/validation/perf_measure/engine_union_tests.rs::intervals_count_each_millisecond_once_and_names_are_sorted_and_distinct`
- The median is the middle of the sorted runs: `tests/validation/perf_measure/median_tests.rs::middle_of_sorted_runs`
- The version and commit are read from the first nonempty line: `tests/validation/perf_measure/version_line_tests.rs::reads_cctao_version_and_commit_from_first_nonempty_line`
- An unresolved base exits two without creating telemetry: `tests/world/telemetry_real.rs::unresolved_base_writes_no_telemetry`
- Output on stderr reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_import
- Missing rules stops discovery: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`no rules`)
- Outside repository stops restore: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`outside`)
- Missing home refuses restore: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`no home`)
- No matching record succeeds with record path: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`empty`)
- Unreadable record refuses restore: `src/app/integration/run_import_tests.rs::import_preconditions_and_empty_restore` (`blocked`)
- Preview needs no home: `src/app/integration/import_restore_tests.rs::dry_run_without_home`
- Preview describes moves without writing: `src/app/integration/import_restore_tests.rs::dry_run_describes_move_without_changes`
- Explicit rules locate parent settings: `src/app/integration/import_restore_tests.rs::import_finds_parent_settings_and_preserves_other_config`
- Import writes rules and record: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`ruff.toml`)
- Restore selects open import and succeeds: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`pyproject.toml`)
- Restore needs no rule file: `src/app/integration/import_restore_tests.rs::restore_without_rule_file`
- Restore refusal exits one: `src/app/integration/import_restore_tests.rs::restore_refusals_leave_files_unchanged` (`missing old`)
- An existing matching Ruff rule receives tao-ruff.toml without changing its check, severity or fix: `src/app/integration/import_restore_tests.rs::import_existing_rule_receives_settings_config`
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_install
- Non-UTF-8 path rejected before placement: `tests/install/record.rs::a_home_that_is_not_utf8_refuses_install`
- Newline rejected before placement: `tests/install/uninstall.rs::a_newline_in_home_refuses_install`
- Carriage return rejected before placement: `tests/install/uninstall.rs::a_carriage_return_in_home_refuses_install`
- Interactive selection limits targets: `tests/install/harnesses.rs::interactive_picker_receives_detected_harnesses_and_wires_only_selection`
- No targets in noninteractive mode explains how to wire: `tests/install/harnesses.rs::noninteractive_without_yes_or_targets_wires_nothing_and_explains_how`
- Unsafe state folder prevents installation: `tests/install/state_folders.rs::install_state_file`
- Unreadable record stops placement: `tests/install/record.rs::a_symlink_at_the_record_path_is_refused_and_its_target_untouched`
- Placement succeeds with source bytes: `tests/install/placement.rs::places_executable_with_source_bytes`
- Reinstallation uses prior record: `tests/install/harnesses.rs::reinstall_replaces_what_install_placed`
- Failed placement exits one and removes temporary file: `tests/install/placement.rs::failed_reinstall_cleans_up_the_temporary_file`
- State substitution after placement prevents record write: `tests/install/state_folders.rs::state_race_install_link`
- First record failure names uncovered paths: `tests/install/record.rs::first_install_failed_record_names_every_uncovered_path`
- Reinstall record failure with no additions keeps prior coverage: `tests/install/record.rs::reinstall_failed_record_with_nothing_added_remains_covered`
- Reinstall record failure names new uncovered paths: `tests/install/record.rs::reinstall_failed_record_names_new_skill_paths_as_uncovered`
- Simultaneous application and record failures report the application error first, naming the binary path: `src/app/integration/run_install_tests.rs::conditions_application_error_first`
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_install_with
- State changes before directory creation: `src/app/integration/state_swap_install_tests.rs::conditions_state_changes_before_directory_creation`
- State changes immediately after directory creation: `src/app/integration/state_swap_install_tests.rs::conditions_state_changes_immediately_after_directory_creation`

## run_key
- Length-prefixed rule and engine plus ordered file and read paths form stable hexadecimal key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`
- Read relative to rule folder, files before reads: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`
- Changed file changes key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files` (`a.py`)
- Changed extra input changes key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files` (`ruff.toml`)
- Unreadable file suppresses key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files` (`a.py`)
- Unreadable extra input suppresses key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files` (`ruff.toml`)
- Unknown files skip key and all reads: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`
- Unknown additional inputs skip key and all reads: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`
- Known empty lists still produce a key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`
- Moving a path between lists changes the key: `src/app/run_key_tests.rs::run_key_serializes_fields_and_reads_listed_files`

## run_loosened
- JSON writes DEL and the C1 control CSI in the loosenings report as `\u007f` and `\u009b`; both parse back unchanged: `src/app/integration/run_loosened_tests.rs::loosened_json_escapes_controls_in_exception_text`
- Missing rule file exits two before base lookup: `src/app/integration/run_loosened_tests.rs::loosened_needs_a_rule_file_before_it_reads_the_base`
- rev names nothing: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rev names nothing`)
- rev_parse git error: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rev_parse git error`)
- blob_at git error: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`blob_at git error`)
- blob missing: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`blob missing`)
- not UTF-8: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`not UTF-8`)
- base problems: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`base problems`)
- now problems: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`now problems`)
- commits since the base unreadable: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`commits since the base unreadable`)
- rule check file unreadable: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`rule check file unreadable`)
- something loosened: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`something loosened`)
- nothing loosened: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`nothing loosened`)
- Settings preference change named: `src/app/integration/run_loosened_tests.rs::settings_win_and_the_project_ruff_settings_are_listed` (`settings_win project to tao`)
- Project config change named: `src/app/integration/run_loosened_tests.rs::settings_win_and_the_project_ruff_settings_are_listed` (`ruff.toml beside the rule file changed`)
- Unchanged project settings omitted: `src/app/integration/run_loosened_tests.rs::settings_win_and_the_project_ruff_settings_are_listed` (`ruff.toml unchanged`)
- Nonempty JSON lists loosenings with exit one and next step: `tests/world/rules_loosened_real.rs::rule_and_exception_kinds_in_order`
- Empty JSON gives exit zero and nothing to do: `tests/world/rules_loosened_real.rs::unchanged_is_not_loosened`
- Tighter rules give zero loosenings and exit zero in text and JSON: `tests/world/rules_loosened_real.rs::tighter_is_not_loosened` (`TIGHT_NOW`)
- ESC, NUL and CR in loosened next path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/app/run_rules_tests.rs::loosened_json_next_escapes_control_characters` (`esc in loosened next path`, `nul in loosened next path`, `cr in loosened next path`)
- Text output passes the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_rules
- Text output escapes controls in an exception's `reason`: `src/app/run_rules_tests.rs::control_escape_reason_text_and_json` (`text`)
- JSON contains no raw controls in an exception's `reason` and parses back to the original string: `src/app/run_rules_tests.rs::control_escape_reason_text_and_json` (`json`)
- Base selects comparison instead of listing: `src/app/integration/run_loosened_tests.rs::each_outcome_with_its_exit_and_text` (`something loosened`)
- Discovery failure text stays on stderr: `src/app/run_rules_tests.rs::outside_a_repository_is_an_error_on_stderr_and_nothing_on_stdout`
- Missing rule file also yields JSON error: `src/app/run_rules_tests.rs::a_missing_rule_file_under_json_is_also_an_object_on_stdout`
- Explicit path relative to working directory, top queried once: `src/app/run_rules_tests.rs::the_rules_flag_reads_relative_to_cwd_and_asks_for_the_top_once`
- Explicit rule path works without repository: `tests/validation/cli_cctao.rs::rules_flag_works_outside_a_repository`
- Text lists each problem with exit two: `src/app/run_rules_tests.rs::text_problems_one_line_each_then_the_fix_with_exit_2`
- JSON includes problems and fix with exit two: `src/app/run_rules_tests.rs::json_problems_with_exit_2_and_the_fix`
- Text success ends with next step: `src/app/run_rules_tests.rs::text_lists_the_rules_then_nothing_to_do`
- JSON success prints a single object with exit zero: `src/app/run_rules_tests.rs::json_lists_the_rules_with_exit_0_as_one_object`
- Append marked project rule: `src/app/run_rules_tests.rs::the_project_ruff_rule_is_listed_marked_and_counted_when_the_seam_gives_one` (`project selectors`)
- No project rule if absent: `src/app/run_rules_tests.rs::the_project_ruff_rule_is_listed_marked_and_counted_when_the_seam_gives_one` (`no project selectors`)
- Project lookup error leaves original rules: `src/app/run_rules_tests.rs::the_project_ruff_rule_is_listed_marked_and_counted_when_the_seam_gives_one` (`project folder cannot be resolved`)
- No-file reasons reach not-applicable list: `src/app/run_rules_tests.rs::the_rules_the_no_file_seam_settles_at_top_are_listed_not_applicable_with_its_why`
- Availability is per rule in rule folder: `src/app/run_rules_tests.rs::listing_asks_about_each_rule_in_the_rule_file_folder`
- Unavailable engine still lists successfully without warning: `src/app/run_rules_tests.rs::text_with_an_engine_not_available_still_exits_0_with_nothing_to_do`
- Unavailable JSON lists reason with exit zero: `src/app/run_rules_tests.rs::json_with_an_engine_not_available_still_exits_0_and_says_why`
- Version queried once per installed engine: `src/app/run_rules_tests.rs::listing_warns_once_per_engine_without_changing_output` (`newer text`)
- Warnings leave JSON intact: `src/app/run_rules_tests.rs::listing_warns_once_per_engine_without_changing_output` (`newer json`)
- Expiration includes UTC expiry date: `src/app/run_rules_tests.rs::an_exception_holds_through_its_expires_day_in_utc_and_is_listed_expired_from_the_day_after`
- whenever the project's ruff settings cannot be read, ruff-project is left off, the other rules are listed, the exit is kept and one stderr warning gives the check's why: `tests/world/ruff_settings_unreadable_real.rs::rules_warns_once_with_check_why_and_keeps_listing_and_exit`
- a rule-file folder that does not resolve gives the same one stderr warning with the folder's why, and stdout and exit as with no project selectors: `src/app/run_rules_tests.rs::the_project_ruff_rule_is_listed_marked_and_counted_when_the_seam_gives_one` (`project folder cannot be resolved`)
- Output on stderr reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_state
- JSON writes DEL and the C1 control CSI in `state_folder` as `\u007f` and `\u009b`; both parse back unchanged: `src/app/run_state_tests.rs::control_escape_show_json_home_round_trip`
- Show text is read-only: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`off, json=false`)
- Show JSON is read-only: `src/app/integration/state_show_tests.rs::state_show_reads_home_without_writing` (`off, json=true`)
- Missing home refuses switch: `src/app/run_state_tests.rs::switch_requires_home` (`missing`)
- Empty home refuses switch: `src/app/run_state_tests.rs::switch_requires_home` (`empty`)
- Switch off names state folder: `src/app/integration/state_switch_tests.rs::state_off_suppresses_recording_without_changing_findings_or_exit`
- Switch on confirms recording: `src/app/integration/state_switch_tests.rs::state_off_suppresses_recording_without_changing_findings_or_exit`
- Switch keeps unrelated config bytes: `src/app/integration/state_switch_tests.rs::state_switch_preserves_config_bytes_except_the_state_value`
- Write refusal names config and preserves original: `src/app/integration/state_switch_tests.rs::state_switch_refuses_invalid_toml_without_modifying_it`
- Blocked folder named in remedy: `src/app/integration/state_switch_tests.rs::state_switch_names_a_linked_folder_without_writing_through_it`
- Show reads recording off through a config link and names the link rather than its target: `src/app/integration/state_link_check_tests.rs::linked_config_controls_checks_and_state_show` (`off`)
- Switching a linked config exits 2 with the config path and leaves both link and target unchanged: `src/app/integration/state_switch_tests.rs::state_switch_refuses_a_linked_config_without_writing_through_it`
- Text output passes the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_stats
- JSON writes DEL and the C1 control CSI in a repository's `folder` as `\u007f` and `\u009b`; both parse back unchanged: `src/app/run_stats_tests.rs::control_escape_stats_json_folder_round_trip`
- 7 days: both files, the edge counts: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`7 days: both files, the edge counts`)
- 30 days: everything, most saved first: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`30 days: everything, most saved first`)
- 1 hour: the edge counts: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`1 hour: the edge counts`)
- from 2026-11-30: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`from 2026-11-30`)
- json: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`json`)
- no log: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`no log`)
- no home folder: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`no home folder`)
- bad lines in both files: one count: `src/app/integration/run_stats_tests.rs::run_stats_prints_the_totals_of_both_logs` (`bad lines in both files: one count`)
- Day span overflowing or predating epoch clamps to zero: `src/app/integration/run_stats_tests.rs::conditions_stats_epoch` (`days before epoch`, `days overflow`)
- Hour span overflowing or predating epoch clamps to zero: `src/app/integration/run_stats_tests.rs::conditions_stats_epoch` (`hours before epoch`, `hours overflow`)
- Text output passes the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`
- Output on stderr reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_uninstall
- Unsafe state folder stops removal: `tests/install/state_folders.rs::uninstall_state_file`
- Open import restored: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`restore`)
- Import restore is stamped with the passed clock: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`restore`)
- Import failure keeps installed files and record: `src/app/integration/uninstall_restore_tests.rs::uninstall_restores_or_reports_each_import` (`refused`)
- No record succeeds without removal: `tests/install/uninstall.rs::uninstall_without_record_succeeds_without_removing_anything`
- Record read refusal preserves target: `tests/install/record.rs::a_symlink_at_the_record_path_is_refused_and_its_target_untouched`
- File removal failure before running binary keeps record: `tests/install/uninstall.rs::a_failed_file_removal_before_the_running_binary_keeps_it_and_the_record`
- Running binary removed once: `tests/install/uninstall.rs::uninstall_run_by_the_placed_binary_removes_it_once`
- Post-binary failure names record and remaining folders: `tests/install/uninstall.rs::a_failed_folder_removal_after_the_running_binary_names_the_record_and_remaining_folders`
- Record removal refusal after running binary names manual cleanup: `tests/install/state_folders.rs::state_race_uninstall_running_link`
- Record removal refusal without running binary gives retry guidance: `tests/install/state_folders.rs::state_race_uninstall_not_running_link`
- Normal removal keeps pre-existing folders: `tests/install/uninstall.rs::uninstall_restores_home_snapshot_and_preserves_preexisting_bin`
- State folder failure names state folder: `tests/install/uninstall.rs::a_failed_state_folder_removal_names_the_state_folder`
- Remaining local folder named after record removal: `tests/install/uninstall.rs::a_failed_local_folder_removal_names_the_remaining_folder`
- Running binary removal failure exits one, names cctao uninstall and keeps the record: `src/app/integration/run_uninstall_tests.rs::conditions_running_binary_error`
- A locked running binary stays in place and the next step names a copy outside the bin folder: `src/app/integration/run_uninstall_tests.rs::conditions_running_binary_error` (cfg(windows))
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## run_uninstall_with
- State changes between reading record and first removal: `src/app/integration/state_swap_uninstall_tests.rs::conditions_state_changes_between_reading_record_and_first_removal`

## same_file
- Off unix, distinct files compare as the same: `src/home_files/integration/same_file_windows_tests.rs::same_file_accepts_distinct_regular_files_on_windows` (cfg(windows))
- Lookup and open of the same file agree: `src/home_files/integration/same_file_tests.rs::same_file_accepts_look_and_open_of_same_file` (cfg(unix))
- Hard link identifies the same file: `src/home_files/integration/same_file_tests.rs::same_file_accepts_hard_link_to_looked_at_file` (cfg(unix))
- Distinct files with identical contents differ: `src/home_files/integration/same_file_tests.rs::same_file_rejects_distinct_files_with_identical_content` (cfg(unix))
- Replacement at the same path differs: `src/home_files/integration/same_file_tests.rs::same_file_rejects_replacement_at_same_path` (cfg(unix))

## saved_json
- Preserve counted order and rule, engine and chars without ran: `src/output/saved_json_tests.rs::savings_contract_emits_counted_rules_in_order_without_ran_and_all_totals`
- Keep run, character, token and percentage totals: `src/output/saved_json_tests.rs::savings_contract_emits_counted_rules_in_order_without_ran_and_all_totals`
- Empty counts give empty array and zero totals: `src/output/saved_json_tests.rs::savings_contract_empty_counts_are_an_empty_array`
- ESC, NUL and CR in rule are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/saved_json_tests.rs::counted_strings_escape_control_characters` (`esc in rule`, `nul in rule`, `cr in rule`)
- ESC, NUL and CR in engine are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/saved_json_tests.rs::counted_strings_escape_control_characters` (`esc in engine`, `nul in engine`, `cr in engine`)

## savings_from
- Round both totals down below half: `src/output/savings_from_tests.rs::savings_contract_rounds_character_counts_half_up_for_both_totals`
- Round both totals up at half and above: `src/output/savings_from_tests.rs::savings_contract_rounds_character_counts_half_up_for_both_totals`
- Sum characters before rounding: `src/output/savings_from_tests.rs::savings_contract_sums_run_characters_before_rounding`
- Larger output floors savings and percent at zero: `src/output/savings_from_tests.rs::savings_contract_floors_savings_at_zero_when_output_exceeds_baseline`
- Zero baseline yields zero percent: `src/output/savings_from_tests.rs::savings_contract_zero_baseline_has_zero_percent`
- Positive difference gives saved tokens: `src/output/savings_from_tests.rs::savings_contract_percentage_rounds_down`
- Fractional percentage rounds down: `src/output/savings_from_tests.rs::savings_contract_percentage_rounds_down`
- Count only ran entries even with zero characters: `src/output/savings_from_tests.rs::savings_contract_counts_runs_independently_of_character_totals`
- Keep both character totals: `src/output/savings_from_tests.rs::savings_contract_counts_runs_independently_of_character_totals`
- No counts or output produces all zeros: `src/output/savings_from_tests.rs::savings_contract_empty_counts_and_empty_output_are_all_zero`
- Maximum characters round without overflow: `src/output/savings_from_tests.rs::savings_contract_large_percentage_calculation_does_not_overflow`
- Full savings give 100 percent: `src/output/savings_from_tests.rs::savings_contract_large_percentage_calculation_does_not_overflow`
- Sum exactly at maximum stays representable: `src/output/savings_from_tests.rs::savings_contract_large_percentage_calculation_does_not_overflow` (`exact limit`)
- Sum above maximum saturates: `src/output/savings_from_tests.rs::savings_contract_large_percentage_calculation_does_not_overflow` (`saturates`)

## savings_line_on
- No switches or session defaults to off: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`nothing`)
- CCTAO_TOKENS_SAVED=1 turns the line on: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`env 1`)
- CCTAO_TOKENS_SAVED=0 turns the line off: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`env 0`)
- `yes` does not enable the line: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`env other value ignored`)
- Unrecognized environment value allows config to enable the line: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`env other value falls to config`)
- Config true enables the line: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`config true`)
- Config false disables the line: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`config false`)
- Environment 1 overrides config false: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`env 1 beats config false`)
- Environment 0 overrides config true: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`env 0 beats config true`)
- Environment 0 overrides the team session: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`env 0 beats CODETEAM_SESSION`)
- Plain CODETEAM_SESSION enables the line: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`CODETEAM_SESSION plain`)
- Nonplain CODETEAM_SESSION leaves it off: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`CODETEAM_SESSION not plain`)
- CCTAO_SESSION alone leaves it off: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`CCTAO_SESSION alone`)
- Config false overrides the team session: `src/home_files/savings_line_on_tests.rs::savings_line_on_takes_the_first_that_applies` (`config false beats CODETEAM_SESSION`)

## savings_log_line
- Invalid folder byte appears as the Unicode replacement character in JSON: `src/home_files/savings_log_line_tests.rs::savings_log_line_writes_invalid_folder_bytes_lossily` (cfg(unix))
- JSON fields in order give UTC time, folder, check verb, output and baseline tokens and session without a trailing newline: `src/home_files/savings_log_line_tests.rs::savings_contract_line_has_exact_keys_order_values_and_escaping` (`session-1`)
- Quotes and backslashes in folder and session round-trip through JSON: `src/home_files/savings_log_line_tests.rs::savings_contract_line_has_exact_keys_order_values_and_escaping` (`/work/a"b`)
- Missing session is JSON null: `src/home_files/savings_log_line_tests.rs::savings_contract_line_has_exact_keys_order_values_and_escaping` (`None`)
- ESC, NUL and CR in folder are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/home_files/savings_log_line_tests.rs::savings_log_line_escapes_control_characters` (`esc in folder`, `nul in folder`, `cr in folder`)
- ESC, NUL and CR in session are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/home_files/savings_log_line_tests.rs::savings_log_line_escapes_control_characters` (`esc in session`, `nul in session`, `cr in session`)

## select_rules
- No kind retains both lists: `src/app/select_rules_tests.rs::no_kind_keeps_both_lists_whole`
- Security selects only security rules: `src/app/select_rules_tests.rs::security_keeps_the_security_rule_alone`
- Quality selects only quality rules: `src/app/select_rules_tests.rs::quality_keeps_the_quality_rule_alone`
- Filtering retains folder, owner and exceptions: `src/app/select_rules_tests.rs::a_kind_keeps_the_folder_owner_and_exceptions`
- Security retains matching inactive rules in order: `src/app/select_rules_tests.rs::security_lists_only_the_security_not_applicable_rules_in_order`
- Quality limits inactive rules too: `src/app/select_rules_tests.rs::quality_lists_only_the_quality_not_applicable_rule`

## serde_name
- String gives unquoted text: `src/output/serde_name_tests.rs::a_json_string_is_its_text`
- Non-string gives empty text: `src/output/serde_name_tests.rs::a_json_number_is_empty`
- Serialization error gives empty text: `src/output/serde_name_tests.rs::an_error_is_empty`

## session_counts
- Session counts first run and changes but not repeats: `src/app/integration/run_check_home_tests.rs::session_store_tracks_first_repeat_and_changed_file`
- Unknown paths count without storage: `src/app/integration/run_check_home_tests.rs::session_keys_count_each_readable_run_once` (`unknown files`)
- Unreadable input counts without storage: `src/app/integration/run_check_home_tests.rs::session_keys_count_each_readable_run_once` (`missing file`)
- Blocked store counts without storage: `src/app/integration/run_check_home_tests.rs::session_keys_count_each_readable_run_once` (`blocked store`)
- No session counts every run: `src/app/integration/run_check_home_tests.rs::no_session_counts_every_run_and_logs_null`
- Recording off gives zero counts and no keys: `src/app/integration/state_switch_tests.rs::state_off_suppresses_recording_without_changing_findings_or_exit`

## session_keys
- Invalid session name returns no keys even when the store exists: `src/home_files/integration/session_keys_tests.rs::session_keys_cases` (`invalid_name`)
- Blank lines are ignored and duplicate keys appear once: `src/home_files/integration/session_keys_tests.rs::session_keys_cases` (`blank_and_duplicate`)
- Symlink at the keys file returns no keys: `src/home_files/integration/session_keys_tests.rs::session_keys_refuses_file_symlink` (cfg(unix))
- Missing store permits a first key: `src/app/integration/run_check_home_tests.rs::session_store_tracks_first_repeat_and_changed_file` (`first`)
- Stored key suppresses a repeated run: `src/app/integration/run_check_home_tests.rs::session_store_tracks_first_repeat_and_changed_file` (`repeat`)
- Stored key does not suppress a changed run: `src/app/integration/run_check_home_tests.rs::session_store_tracks_first_repeat_and_changed_file` (`changed`)
- Blocked store counts the run again: `src/app/integration/run_check_home_tests.rs::session_keys_count_each_readable_run_once` (`blocked store`)
- Different sessions count independently before a repeat in the same session: `tests/validation/savings_real_engine.rs::real_ruff_text_baseline_matches_json_or_reports_unavailable`

## set_state_line
- Adding top-level state leaves the table's state value unchanged: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`state inside table`)
- Adding state leaves the separate `stateful` key intact: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`stateful is another key`)
- Empty text gets a single LF-terminated state line: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`empty`)
- New line precedes comments and keys: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`insert above other keys`)
- Insertion follows CRLF style: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`insert keeps CRLF`)
- New top-level key precedes a table: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`insert above a table`)
- Bare key gets the requested boolean: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`replace bare`)
- Matching value stays unchanged: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`same value kept`)
- Indentation, spacing and trailing comment survive replacement: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`indent, blanks and comment kept`)
- Compact assignment stays compact without a final newline: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`no blanks`)
- Double-quoted key keeps its quotes: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`double-quoted key`)
- Single-quoted key keeps its quotes and comment: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`single-quoted key`)
- Replacement preserves adjacent keys and CRLFs: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`first state line only, CRLF kept`)
- Hash inside a string is part of the replaced value: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`string value with a hash`)
- State table gets the one-line key error: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`state table`)
- Dotted state key gets the one-line key error: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`dotted key`)
- Multiline array gets the one-line key error: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value` (`multi-line value`)
- Malformed TOML gets a distinct nonempty single-line error: `src/home_files/set_state_line_tests.rs::set_state_line_sets_only_the_state_value`

## settings_bytes_at
- A folder at a settings name yields None: `src/app/integration/settings_bytes_at_tests.rs::settings_bytes_at_reads_files_and_distinguishes_errors` (`folder`)
- A dangling symbolic link at a settings name yields None: `src/app/integration/settings_bytes_at_tests.rs::settings_bytes_at_reads_files_and_distinguishes_errors` (`dangling symbolic link`) (cfg(unix))
- Missing file gives none: `src/app/integration/settings_bytes_at_tests.rs::settings_bytes_at_reads_files_and_distinguishes_errors` (`absent`)
- Regular file yields original bytes: `src/app/integration/settings_bytes_at_tests.rs::settings_bytes_at_reads_files_and_distinguishes_errors` (`file bytes`)
- A failed look is returned as an error: `src/app/integration/settings_bytes_at_tests.rs::settings_bytes_at_reads_files_and_distinguishes_errors` (`unreadable path`)
- Regular file read failure is not absence: `src/app/integration/import_restore_tests.rs::import_unreadable_settings_rows` (`higher unreadable file`)

## settings_file_at
- Regular file true: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`file`)
- Directory false: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`folder`)
- Missing false: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`missing`)
- Link to file true: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`link`)
- Dangling link false: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`dangling`)
- A failed look other than missing is returned as an error: `src/app/integration/settings_file_at_tests.rs::settings_file_at_follows_links_and_distinguishes_errors` (`file/child`)

## settings_silencers
- Project source maps with path, setting, entry, rule and count: `src/app/settings_silencers_tests.rs::settings_silencers_rows` (`Project`)
- Tao source preserves watch rule and order: `src/app/settings_silencers_tests.rs::settings_silencers_rows` (`Tao`)

## size_text
- Zero bytes: `src/output/size_text_tests.rs::size_text_units` (`0`)
- Small byte count unchanged: `src/output/size_text_tests.rs::size_text_units` (`312`)
- Last byte before KB: `src/output/size_text_tests.rs::size_text_units` (`1023`)
- First KB: `src/output/size_text_tests.rs::size_text_units` (`1024`)
- Round below half KB down: `src/output/size_text_tests.rs::size_text_units` (`1535`)
- Round half KB up: `src/output/size_text_tests.rs::size_text_units` (`1536`)
- Exact whole KB: `src/output/size_text_tests.rs::size_text_units` (`319488`)
- Last KB value rounds to 1024 KB: `src/output/size_text_tests.rs::size_text_units` (`1048575`)
- First MiB shows one decimal: `src/output/size_text_tests.rs::size_text_units` (`1048576`)
- Fractional MiB: `src/output/size_text_tests.rs::size_text_units` (`1572864`)
- Whole MiB keeps trailing zero: `src/output/size_text_tests.rs::size_text_units` (`16777216`)
- Below half tenth rounds down: `src/output/size_text_tests.rs::size_text_units` (`16829644`)
- First byte above half tenth rounds up: `src/output/size_text_tests.rs::size_text_units` (`16829645`)
- Maximum byte count formats without overflow: `src/output/size_text_tests.rs::size_text_units` (`18446744073709551615`)

## split_exceptions
- No exceptions leave both lists empty: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order` (`empty`)
- Undated stays in force: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order` (`undated`)
- Expiry today still holds: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order`
- Future expiry stays active: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order`
- Earlier dates expire with dates attached: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order`
- Both lists preserve file order: `src/output/split_exceptions_tests.rs::in_force_and_expired_on_the_day_in_file_order`

## split_ruff_settings
- Combine select and extend-select before lint selectors in first-seen order: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`every key, top level before lint, first seen once`)
- Combine ignore and extend-ignore across levels without duplicate codes: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`every key, top level before lint, first seen once`)
- Merge per-file and extended per-file codes by glob and retain distinct globs: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`every key, top level before lint, first seen once`)
- Keep unrelated top-level values and nested lint settings: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`every key, top level before lint, first seen once`)
- Drop the emptied lint table and leave absent silencers empty: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`lint left with nothing else is dropped`)
- Name lint.select when its value is not an array: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`a selector not a list`)
- Name extend-ignore when a list item is not a string: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`an ignore with a number`)
- Reject a per-file list in place of a table and name the key: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`a per-file key not a table`)
- Keep a non-table lint value in others: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`integer lint`)
- Keep the format table in others: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`format table`)
- Reject a per-file glob whose code is a string rather than a list: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`a per-file code not in a list`)

## state_folders
- List .local, state and cctao below home outermost first: `src/install/plan/state_folders_tests.rs::state_folders_lists_the_folders_below_home_outermost_first` (`install paths`)
- Include a direct child alone: `src/install/plan/state_folders_tests.rs::state_folders_lists_the_folders_below_home_outermost_first` (`one below`)
- Exclude home itself: `src/install/plan/state_folders_tests.rs::state_folders_lists_the_folders_below_home_outermost_first` (`the home folder itself`)
- Return no folders for an unrelated path: `src/install/plan/state_folders_tests.rs::state_folders_lists_the_folders_below_home_outermost_first` (`outside home`)

## state_json
- `overrides` is `{"in_force": [...]}` with no `not_applied` key: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`two settings`)
- No home gives null entries, recording false and bounds: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`no home folder`)
- Missing entries retain paths and null fields without not_read: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`nothing there`)
- Unreadable entries include not_read and null fields: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`state folder refused`)
- Recording off: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`nothing there`)
- Ignored config carries reason: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`nothing there`)
- Recording on and state path: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Missing configuration indicates defaults: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Savings log includes older size: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Log last time retained: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Telemetry totals include older bytes: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Telemetry file order and stems or paths preserved: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Unreadable telemetry file gives reason: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Empty telemetry log has no last entry: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Session totals include oldest UTC date: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Install record retained: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Import record includes log facts: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Retention bounds present: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Read config is neither missing nor ignored: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`sparse`)
- Missing telemetry file retains identity: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`sparse`)
- No oldest session date when empty: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`sparse`)
- Unreadable older log has no numeric size: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`sparse`)
- Empty savings has no last entry: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`sparse`)
- Last log includes folder: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Installed bytes have null last and lines: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- Absent older size is null: `src/output/state_json_tests.rs::state_json_given_sizes_and_lines` (`everything there`)
- ESC, NUL and CR in state folder are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in state folder`, `nul in state folder`, `cr in state folder`)
- ESC, NUL and CR in config path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in config path`, `nul in config path`, `cr in config path`)
- ESC, NUL and CR in savings path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in savings path`, `nul in savings path`, `cr in savings path`)
- ESC, NUL and CR in telemetry path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in telemetry path`, `nul in telemetry path`, `cr in telemetry path`)
- ESC, NUL and CR in telemetry file path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in telemetry file path`, `nul in telemetry file path`, `cr in telemetry file path`)
- ESC, NUL and CR in sessions path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in sessions path`, `nul in sessions path`, `cr in sessions path`)
- ESC, NUL and CR in installed path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in installed path`, `nul in installed path`, `cr in installed path`)
- ESC, NUL and CR in imports path are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in imports path`, `nul in imports path`, `cr in imports path`)
- ESC, NUL and CR in ignored are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in ignored`, `nul in ignored`, `cr in ignored`)
- ESC, NUL and CR in not_read are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in not_read`, `nul in not_read`, `cr in not_read`)
- ESC, NUL and CR in last.folder are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in last.folder`, `nul in last.folder`, `cr in last.folder`)
- ESC, NUL and CR in last.time are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/state_json_tests.rs::state_json_escapes_control_characters` (`esc in last.time`, `nul in last.time`, `cr in last.time`)

## state_text
- Settings in force are listed in name order: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`two settings`)
- No home prints only absent variable and no-state line: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`no home folder`)
- Missing paths marked none: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`nothing there`)
- Refused paths carry reason: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`state folder refused`)
- Recording off: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`nothing there`)
- Ignored config carries reason: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`nothing there`)
- Recording on and state path: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Missing configuration indicates defaults: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Savings log includes older size: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Log last time retained: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- The telemetry total includes older bytes (three repositories, 1.6 MiB in all): `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Telemetry file order and stems or paths preserved: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Unreadable telemetry file gives reason: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Empty telemetry log has no last entry: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Session totals include oldest UTC date: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Install record retained: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Import record includes log facts: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Retention bounds present: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Read config is neither missing nor ignored: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- Missing telemetry file retains identity: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- No oldest session date when empty: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- Unreadable older log has no numeric size: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- Empty savings has no last entry: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- Unreadable older log states reason: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`sparse`)
- Recording on suggests off: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Last telemetry includes folder: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Missing older log omitted: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Log field descriptions follow sections: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`everything there`)
- Recording off suggests on: `src/output/state_text_tests.rs::state_text_given_sizes_and_lines` (`nothing there`)

## StateBound::DEFAULT
- Each log file holds at most 16 MiB (16,777,216 bytes): `src/home_files/state_bound_tests.rs::state_bound_default_is_16_mib_per_file_and_30_idle_days`
- Each session's keys file holds at most 16 MiB (16,777,216 bytes): `src/home_files/state_bound_tests.rs::state_bound_default_is_16_mib_per_file_and_30_idle_days`
- A keys file may stay unchanged for 30 days (2,592,000 seconds): `src/home_files/state_bound_tests.rs::state_bound_default_is_16_mib_per_file_and_30_idle_days`

## stats_json
- Epoch and empty repositories with zero totals: `src/output/stats_json_tests.rs::stats_json_prints_one_object_in_key_order` (`nothing in the period`)
- UTC start: `src/output/stats_json_tests.rs::stats_json_prints_one_object_in_key_order` (`two repositories`)
- Escape folder quotes and backslashes: `src/output/stats_json_tests.rs::stats_json_prints_one_object_in_key_order` (`two repositories`)
- Keep repository order and numeric counts: `src/output/stats_json_tests.rs::stats_json_prints_one_object_in_key_order` (`two repositories`)
- Ordered total, estimate and method fields: `src/output/stats_json_tests.rs::stats_json_prints_one_object_in_key_order` (`two repositories`)
- ESC, NUL and CR in repository folder are written as `\u001b`, `\u0000` and `\r`, never raw, and parse back: `src/output/stats_json_tests.rs::stats_json_escapes_control_characters` (`esc in repository folder`, `nul in repository folder`, `cr in repository folder`)

## stats_text
- No repositories still prints zero total and method: `src/output/stats_text_tests.rs::stats_text_prints_each_repository_the_total_and_the_method` (`nothing in the period`)
- Repository lines in order: `src/output/stats_text_tests.rs::stats_text_prints_each_repository_the_total_and_the_method` (`two repositories`)
- Group checks and saved tokens: `src/output/stats_text_tests.rs::stats_text_prints_each_repository_the_total_and_the_method` (`two repositories`)
- Total precedes method and final newline: `src/output/stats_text_tests.rs::stats_text_prints_each_repository_the_total_and_the_method` (`two repositories`)

## stats_totals_of
- nothing: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`nothing`)
- the edge counts, a second before does not: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`the edge counts, a second before does not`)
- blank lines ignored, one folder summed: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`blank lines ignored, one folder summed`)
- output above baseline saves 0: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`output above baseline saves 0`)
- both texts summed, most saved first: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`both texts summed, most saved first`)
- a tie goes by folder: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`a tie goes by folder`)
- folder and overall totals saturate: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`folder and overall totals saturate`)
- Malformed JSON skipped: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)
- Missing fields skipped: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)
- Invalid timestamp skipped: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)
- Non-string folder skipped: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)
- Negative output skipped: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)
- Non-numeric baseline counted as skipped even before period: `src/app/stats_totals_of_tests.rs::stats_totals_of_sums_the_period_per_folder` (`bad lines skipped and counted, in the period or not`)

## StatsWorld::real
- Real log reader finds recorded check under supplied home: `src/app/integration/stats_tests.rs::check_without_line_is_counted_by_stats`
- Current time comes from the passed clock: `src/app/integration/stats_tests.rs::check_without_line_is_counted_by_stats`
- Home is the passed value: `src/app/integration/stats_tests.rs::check_without_line_is_counted_by_stats`

## string_list
- Read all string elements in order: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`every key, top level before lint, first seen once`)
- Reject a scalar string: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`a selector not a list`)
- Reject an array containing a number: `src/ruff_import/settings/split_ruff_settings_tests.rs::split_ruff_settings_rows` (`an ignore with a number`)
- Accept an empty string list and add the gained code: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`empty ignore list`)

## sweep_keys
- Missing sessions folder stops the sweep: `src/home_files/integration/sweep_keys_tests.rs::sweep_keys_missing_sessions_folder_leaves_parent_untouched`
- Idle file without the `.keys` suffix remains: `src/home_files/integration/sweep_keys_tests.rs::sweep_keys_cases` (`non_keys`)
- Keys file exactly at the idle limit remains: `src/home_files/integration/sweep_keys_tests.rs::sweep_keys_cases` (`exact_idle`)
- Keys file one second past the idle limit is removed: `src/home_files/integration/sweep_keys_tests.rs::sweep_keys_cases` (`past_idle`)
- Idle `.keys` directory remains a directory: `src/home_files/integration/sweep_keys_tests.rs::sweep_keys_cases`
- Idle `.keys` link remains a link: `src/home_files/integration/sweep_keys_tests.rs::sweep_keys_cases`
- Linked sessions folder leaves idle keys in its target unchanged: `src/home_files/integration/sweep_keys_tests.rs::sweep_keys_refuses_linked_sessions_folder`
- Locked store stays intact while another idle store is removed: `src/home_files/integration/sweep_keys_tests.rs::sweep_keys_continues_after_removal_failure` (cfg(windows))
- Another session idle for 31 days loses its keys file: `src/app/integration/state_bound_tests.rs::state_bound_sweeps_only_other_idle_session_keys` (`old.keys`)
- Another session idle for one day keeps its bytes: `src/app/integration/state_bound_tests.rs::state_bound_sweeps_only_other_idle_session_keys` (`recent.keys`)
- Current session keeps both existing and newly appended lines: `src/app/integration/state_bound_tests.rs::state_bound_sweeps_only_other_idle_session_keys` (`test-session.keys`)

## telemetry_bytes
- Empty totals zero: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`no files`)
- Missing older adds nothing: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`one file, no older`)
- Add readable older size: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`a file and its older`)
- Unreadable older contributes zero: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`an older not read adds 0`)
- Missing file contributes zero: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`files not read add 0`)
- Unreadable file contributes zero: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`files not read add 0`)
- The per-file and total sums saturate at u64::MAX: `src/output/telemetry_bytes_tests.rs::telemetry_bytes_sums` (`sum saturates`)

## telemetry_line
- Whole-tree record has format 1, ordered fields, UTC time, version, folder, HEAD and exit 0: `src/home_files/telemetry_line_tests.rs::telemetry_line_writes_the_run_and_the_report_in_order` (`whole tree, no base or kind, empty report`)
- Missing base, mode and kind serialize as null: `src/home_files/telemetry_line_tests.rs::telemetry_line_writes_the_run_and_the_report_in_order` (`whole tree, no base or kind, empty report`)
- Whole tree and empty report give empty paths, engines and rules: `src/home_files/telemetry_line_tests.rs::telemetry_line_writes_the_run_and_the_report_in_order` (`whole tree, no base or kind, empty report`)
- Compared security run records base, compare mode, both paths in order and exit 1: `src/home_files/telemetry_line_tests.rs::telemetry_line_writes_the_run_and_the_report_in_order` (`base compared, kind security, two paths, one engine and one rule`)
- Engine name, version and tested flag match the report: `src/home_files/telemetry_line_tests.rs::telemetry_line_writes_the_run_and_the_report_in_order` (`base compared, kind security, two paths, one engine and one rule`)
- Rule record carries severity, state, reason, findings and silenced count: `src/home_files/telemetry_line_tests.rs::telemetry_line_writes_the_run_and_the_report_in_order` (`base compared, kind security, two paths, one engine and one rule`)
- Folder quote is JSON-escaped: `src/home_files/telemetry_line_tests.rs::telemetry_line_writes_the_run_and_the_report_in_order` (`a quote in the folder is escaped`)
- Watch finding stays in telemetry with its rule, path and message: `src/app/integration/run_check_home_tests.rs::watch_finding_reaches_telemetry_but_not_output_or_savings`
- Invalid folder byte appears as the Unicode replacement character in JSON: `src/home_files/telemetry_line_tests.rs::telemetry_line_writes_invalid_folder_bytes_lossily` (cfg(unix))
- Absent and present base modes serialize to JSON text: `src/home_files/telemetry_line_tests.rs::every_base_mode_serializes_to_text`
- Absent and present rule kinds serialize to JSON text: `src/home_files/telemetry_line_tests.rs::every_kind_serializes_to_text`
- Empty and populated relative path slices serialize to JSON text: `src/home_files/telemetry_line_tests.rs::path_slices_serialize_to_text`
- Empty engine lists and every engine with known and unknown versions serialize to JSON text: `src/home_files/telemetry_line_tests.rs::every_engine_version_serializes_to_text`
- Empty rule records and every engine and rule state with optional reasons and finding lines serialize to JSON text: `src/home_files/telemetry_line_tests.rs::every_rule_record_serializes_to_text`

## thousands
- Zero unchanged: `src/output/thousands_tests.rs::thousands_groups_digits_in_threes` (`0`)
- Last ungrouped value: `src/output/thousands_tests.rs::thousands_groups_digits_in_threes` (`999`)
- First separator: `src/output/thousands_tests.rs::thousands_groups_digits_in_threes` (`1000`)
- Repeat every three digits from right: `src/output/thousands_tests.rs::thousands_groups_digits_in_threes` (`1234567`)
- Maximum integer retains all digits: `src/output/thousands_tests.rs::thousands_groups_digits_in_threes` (`18446744073709551615`)

## tokens_saved_line
- Render estimate with distinct savings, percent, output, run and baseline values: `src/output/tokens_saved_line_tests.rs::savings_contract_renders_the_complete_line_without_an_ask`
- Group token totals and runs at thousands: `src/output/tokens_saved_line_tests.rs::savings_contract_groups_numbers_at_thousands_boundaries`
- Do not group percentage: `src/output/tokens_saved_line_tests.rs::savings_contract_groups_numbers_at_thousands_boundaries`
- No trailing newline: `src/output/tokens_saved_line_tests.rs::savings_contract_groups_numbers_at_thousands_boundaries`

## toml_string
- Use basic quotes for ordinary text: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`appended after a file with comments and no last line ending`)
- Use literal quotes for a backslash without an apostrophe: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a glob string written literal when it holds a backslash and no apostrophe, else basic`)
- Use basic quotes and escape the backslash when an apostrophe rules out literal quotes: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`a glob string written literal when it holds a backslash and no apostrophe, else basic`)
- Quote a glob containing a double quote literally, escape the quote when an apostrophe is present, and escape a control character as Unicode: `src/ruff_import/settings/import_rule_text_tests.rs::import_rule_text_rows` (`glob keys with quotes and a control character`)

## try_append_under_home
- Missing ancestors are created and the line ends in LF: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_creates_folders_and_writes_line_with_newline`
- Existing ancestors permit a second append without truncation: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_appends_two_lines_in_order`
- File in the folder chain stops creation without overwriting it: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_unwritable_path_is_silent_and_unchanged`
- Linked intermediate folder gets no writes: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_does_not_follow_state_folder_link`
- Directory at the record path propagates an append error to import: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`blocked record`)
- Linked file target is not modified: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_does_not_follow_log_link_to_existing_file` (cfg(unix))
- Dangling file link does not create its target: `src/home_files/integration/append_savings_log_tests.rs::savings_contract_does_not_follow_dangling_log_link` (cfg(unix))

## unfit_for_record
- Reject embedded newline: `src/install/plan/unfit_for_record_tests.rs::a_newline_is_unfit`
- Reject trailing carriage return: `src/install/plan/unfit_for_record_tests.rs::a_carriage_return_is_unfit`
- Reject leading tab: `src/install/plan/unfit_for_record_tests.rs::a_tab_is_unfit`
- Reject a path that cannot be represented in UTF-8: `src/install/plan/unfit_for_record_tests.rs::a_path_that_is_not_utf8_is_unfit`
- Accept a plain path: `src/install/plan/unfit_for_record_tests.rs::a_plain_path_is_fit`
- Accept spaces and other controls such as vertical tab: `src/install/plan/unfit_for_record_tests.rs::a_space_or_other_control_character_is_fit`
- Accept non-ASCII UTF-8: `src/install/plan/unfit_for_record_tests.rs::a_non_ascii_utf8_path_is_fit`

## uninstall_order
- Preserve file order when the running executable is elsewhere: `src/install/plan/uninstall_order_tests.rs::files_keep_their_order_when_none_is_the_running_binary`
- Put the running binary after other files and before folders: `src/install/plan/uninstall_order_tests.rs::a_whole_install_removes_the_record_last_and_its_folders_after_it`
- Put nonrecord folders deepest first before the record: `src/install/plan/uninstall_order_tests.rs::a_whole_install_removes_the_record_last_and_its_folders_after_it`
- Preserve input order at equal depth: `src/install/plan/uninstall_order_tests.rs::folders_of_equal_depth_keep_their_order`
- Separate record ancestors from partial name matches and sibling branches: `src/install/plan/uninstall_order_tests.rs::a_folder_that_only_shares_a_name_prefix_with_the_record_is_not_its_ancestor`
- Order record ancestors deepest first in the second list: `src/install/plan/uninstall_order_tests.rs::the_records_folders_go_deepest_first_whatever_order_they_were_given_in`
- Include the recorded record once at the end even when it is the running path: `src/install/plan/uninstall_order_tests.rs::a_recorded_record_is_given_once_at_the_end_of_the_first_list`
- Empty input still schedules the record alone: `src/install/plan/uninstall_order_tests.rs::nothing_recorded_still_removes_the_record`

## unrecordable_path
- Clean paths pass despite a tab in a note: `src/install/plan/unrecordable_path_tests.rs::clean_paths_give_none`
- Empty plan and clean record pass: `src/install/plan/unrecordable_path_tests.rs::an_empty_plan_with_a_clean_record_gives_none`
- Return a record path containing a newline: `src/install/plan/unrecordable_path_tests.rs::a_newline_in_the_record_path_is_found`
- Return a binary path containing a newline: `src/install/plan/unrecordable_path_tests.rs::a_newline_in_the_place_is_found`
- Find a newline after an earlier clean skill: `src/install/plan/unrecordable_path_tests.rs::a_newline_in_a_later_skill_is_found`
- A carriage return in the record takes priority over bad binary and skill paths: `src/install/plan/unrecordable_path_tests.rs::the_first_in_order_is_given_when_several_hold_one`
- A tab in the binary path takes priority over a bad skill path: `src/install/plan/unrecordable_path_tests.rs::the_first_in_order_is_given_when_several_hold_one`
- Accept spaces and other controls in binary and skill paths: `src/install/plan/unrecordable_path_tests.rs::a_space_or_other_control_character_is_recordable`
- Return the original non-UTF-8 binary path: `src/install/plan/unrecordable_path_tests.rs::a_place_that_is_not_utf8_is_found`
- Return the original non-UTF-8 record path: `src/install/plan/unrecordable_path_tests.rs::a_record_path_that_is_not_utf8_is_found`

## unrecorded_next
- No record and nothing placed gives retry: `src/app/unrecorded_next_tests.rs::no_earlier_record_and_nothing_placed_says_nothing_was_placed`
- First placement separates files from folders: `src/app/unrecorded_next_tests.rs::no_earlier_record_separates_files_from_folders`
- Remove folders in reverse order only if empty: `src/app/unrecorded_next_tests.rs::added_folders_are_listed_in_reverse_order_and_only_if_empty`
- Only added folders listed once in reverse order: `src/app/unrecorded_next_tests.rs::earlier_record_with_only_new_folders_lists_each_once_in_reverse_order`
- No additions remain covered: `src/app/unrecorded_next_tests.rs::an_earlier_record_with_nothing_added_still_covers_the_run`
- Only additions need manual cleanup: `src/app/unrecorded_next_tests.rs::an_earlier_record_lists_only_what_this_run_added`
- Duplicate additions and repeated old entries suppressed: `src/app/unrecorded_next_tests.rs::a_duplicate_added_entry_is_listed_once_and_an_earlier_one_pushed_again_not_at_all`
- Files retain placement order: `src/app/unrecorded_next_tests.rs::placed_order_is_kept`

## utc_rfc3339
- Zero seconds gives `1970-01-01T00:00:00Z`: `src/home_files/utc_rfc3339_tests.rs::utc_rfc3339_writes_the_utc_second` (`epoch`)
- Non-midnight time gives `2026-11-26T08:00:00Z`: `src/home_files/utc_rfc3339_tests.rs::utc_rfc3339_writes_the_utc_second` (`non-midnight`)
- Year 2000 includes February 29: `src/home_files/utc_rfc3339_tests.rs::utc_rfc3339_writes_the_utc_second` (`leap day`)
- Last second of 2023 gives `2023-12-31T23:59:59Z`: `src/home_files/utc_rfc3339_tests.rs::utc_rfc3339_writes_the_utc_second` (`year-end second`)
- Year 2100 skips February 29: `src/home_files/utc_rfc3339_tests.rs::utc_rfc3339_writes_the_utc_second` (`century without a leap day`)

## utf8_args
- Arguments that are all UTF-8 come back in order, unchanged: `src/utf8_args_tests.rs::utf8_args_preserves_text_or_reports_first_invalid_argument`
- An argument that is not UTF-8 is a usage error naming the first bad argument's 1-based place, nothing replaced: `src/utf8_args_tests.rs::utf8_args_preserves_text_or_reports_first_invalid_argument` (cfg(unix))

## version_after_name
- Append parenthesized commit: `src/output/version_after_name_tests.rs::the_version_then_the_commit_in_brackets` (`0.1.0, abc1234`)
- Retain unknown commit placeholder: `src/output/version_after_name_tests.rs::the_version_then_the_commit_in_brackets` (`1.2.3, unknown`)

## version_at
- An engine with no version probe returns None on a resolved folder: `src/app/integration/version_at_tests.rs::version_at_rows` (`Tessera on an existing folder`)
- Missing folder returns None: `src/app/integration/version_at_tests.rs::version_at_rows` (`engine on a missing folder`)
- A resolved folder with a readable newer engine version gives Some, so `cctao rules` warns once for it: `tests/world/newer_engine_real.rs::rules_warns_once_for_newer_ruff_named_by_two_rules`

## version_text
- Prefix version and parenthesized commit with cctao: `src/output/version_text_tests.rs::names_cctao_before_the_version_and_the_commit`

## who_of
- Picked commit gives exact id and author without reason: `src/app/who_of_tests.rs::who_of_names_the_picked_commit_or_says_why_not` (`Made(0)`)
- Nonzero index selects corresponding step: `src/app/who_of_tests.rs::who_of_names_the_picked_commit_or_says_why_not` (`Made(1)`)
- Merge gives reason without author: `src/app/who_of_tests.rs::who_of_names_the_picked_commit_or_says_why_not` (`InMerge`)
- Uncommitted change gives reason without author: `src/app/who_of_tests.rs::who_of_names_the_picked_commit_or_says_why_not` (`NotCommitted`)

## windows_names_folder
- Match identical paths: `src/install/plan/windows_names_folder_tests.rs::an_entry_names_the_folder_as_windows_compares_names` (`identical`)
- Ignore ASCII case: `src/install/plan/windows_names_folder_tests.rs::an_entry_names_the_folder_as_windows_compares_names` (`case differs`)
- Ignore a trailing backslash on the entry: `src/install/plan/windows_names_folder_tests.rs::an_entry_names_the_folder_as_windows_compares_names` (`trailing backslash`)
- Ignore a trailing slash on the entry: `src/install/plan/windows_names_folder_tests.rs::an_entry_names_the_folder_as_windows_compares_names` (`trailing slash`)
- Ignore a trailing backslash on the folder: `src/install/plan/windows_names_folder_tests.rs::an_entry_names_the_folder_as_windows_compares_names` (`trailing backslash on the folder`)
- Reject a different parent folder: `src/install/plan/windows_names_folder_tests.rs::an_entry_names_the_folder_as_windows_compares_names` (`a different folder`)
- Reject a longer final component: `src/install/plan/windows_names_folder_tests.rs::an_entry_names_the_folder_as_windows_compares_names` (`a longer name`)
- Require non-ASCII case to match: `src/install/plan/windows_names_folder_tests.rs::an_entry_names_the_folder_as_windows_compares_names` (`non-ASCII letters differ only in case`)
- Two trailing separators do not match the folder: `src/install/plan/windows_names_folder_tests.rs::an_entry_names_the_folder_as_windows_compares_names` (`two trailing separators`)

## write_case_files
- each file inside the folder, in order: `src/app/write_case_files_tests.rs::write_case_files_rows` (`each file inside the folder, in order`)
- a name above the folder is refused, nothing written for it or after it: `src/app/write_case_files_tests.rs::write_case_files_rows` (`a name above the folder is refused, nothing written for it or after it`)
- an absolute name is refused: `src/app/write_case_files_tests.rs::write_case_files_rows` (`an absolute name is refused`)
- a failed write stops the rest: `src/app/write_case_files_tests.rs::write_case_files_rows` (`a failed write stops the rest`)

## write_check_json
- A number is written unchanged with no saved key: `src/app/write_check_json_tests.rs::non_object_keeps_its_shape` (`number`)
- A string is written unchanged with no saved key: `src/app/write_check_json_tests.rs::non_object_keeps_its_shape` (`string`)
- A boolean is written unchanged with no saved key: `src/app/write_check_json_tests.rs::non_object_keeps_its_shape` (`boolean`)
- Object receives saved member without counting it in output: `src/app/integration/run_check_savings_tests.rs::json_has_exact_saved_object_and_one_report_without_the_text_line`
- Output counts Unicode characters rather than bytes: `src/app/integration/run_check_savings_tests.rs::json_counts_unicode_report_characters_not_bytes`
- Null remains unchanged with savings returned: `src/app/write_check_json_tests.rs::non_object_keeps_its_shape` (`null`)
- Array remains unchanged with savings returned: `src/app/write_check_json_tests.rs::non_object_keeps_its_shape` (`array`)
- ESC, NUL, CR, DEL and U+009B in object value are written as `\u001b`, `\u0000`, `\r`, `\u007f` and `\u009b`, never raw, and parse back: `src/app/write_check_json_tests.rs::object_strings_escape_control_characters` (`esc in object value`, `nul in object value`, `cr in object value`, `del in object value`, `csi in object value`)
- A top-level string holding DEL and U+009B is written as `\u007f` and `\u009b` and parses back: `src/app/write_check_json_tests.rs::non_object_keeps_its_shape` (`del and csi`)

## write_check_text
- Writing only the body reports five output characters and zero engine runs: `src/app/write_check_text_tests.rs::write_check_text_propagates_write_errors` (`body`)
- A partial body write returns an error and leaves the written prefix: `src/app/write_check_text_tests.rs::write_check_text_propagates_write_errors` (`body fails`)
- A failed savings line write returns an error without writing the body: `src/app/write_check_text_tests.rs::write_check_text_propagates_write_errors` (`savings fails first`)
- Enabled with one run prints line before unchanged body: `src/app/integration/run_check_savings_tests.rs::text_line_rounds_half_up_and_precedes_the_unchanged_body`
- Zero-length engine output still counts as run: `src/app/integration/run_check_savings_tests.rs::zero_baseline_still_prints_line_for_an_empty_run`
- No run suppresses line even when enabled: `src/app/integration/run_check_savings_tests.rs::only_some_counts_as_a_run_and_none_alone_has_no_line`
- Disabled line keeps body and returned savings: `src/app/integration/run_check_home_tests.rs::disabled_line_leaves_text_json_and_logging_available`
- Body measured in Unicode characters: `src/app/integration/run_check_savings_tests.rs::text_counts_unicode_report_characters_not_bytes`
- Output over baseline floors savings at zero: `src/app/integration/run_check_savings_tests.rs::savings_floor_at_zero_when_output_exceeds_baseline`
- Output reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## write_failure
- Failed JSON output preserves the usage error and next step on stderr and returns 2: `src/app/write_failure_tests.rs::failed_json_output_preserves_the_usage_error`
- Text error only on stderr, exit two: `src/app/write_failure_tests.rs::text_writes_the_error_on_stderr_only_and_returns_2`
- JSON additionally writes error, exit and remedy on stdout: `src/app/write_failure_tests.rs::json_also_writes_the_one_line_object_on_stdout`
- ESC, NUL, CR, DEL and U+009B in error are written as `\u001b`, `\u0000`, `\r`, `\u007f` and `\u009b`, never raw, and parse back: `src/app/write_failure_tests.rs::json_failure_escapes_control_characters` (`esc in error`, `nul in error`, `cr in error`, `del in error`, `csi in error`)
- ESC, NUL, CR, DEL and U+009B in next are written as `\u001b`, `\u0000`, `\r`, `\u007f` and `\u009b`, never raw, and parse back: `src/app/write_failure_tests.rs::json_failure_escapes_control_characters` (`esc in next`, `nul in next`, `cr in next`, `del in next`, `csi in next`)

## write_import
- Valid edit installs config, records and moves settings: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`ruff.toml`)
- Cut import writes backup and remainder: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`pyproject.toml`)
- Invalid edit restores original and returns problems: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`invalid edit`)
- Occupied generated path restores rules without deleting existing config: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`occupied config`)
- Record failure restores rules and removes newly created config: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`blocked record`)
- Move failure restores rules, removes config and closes record: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`missing settings`)
- Mode lookup fails before rule write: `src/app/integration/write_import_tests.rs::conditions_initial_rule_errors` (`missing`)
- Initial rule replacement fails: `src/app/integration/write_import_tests.rs::conditions_initial_rule_errors` (`directory`)
- Invalid edit rollback fails and names rule file: `src/app/write_import_tests.rs::write_import_rows` (`rollback fails`)
- Rollback error appended when original cannot be rewritten: `src/app/write_import_tests.rs::write_import_rows` (`put back fails after config write fails`)
- Rewrite the rule file with the mode read_info gives for it: `src/app/write_import_tests.rs::write_import_rows` (`rollback fails`, `put back fails after config write fails`)
- Rollback error appended when generated config cannot be removed: `src/app/integration/write_import_tests.rs::blocked_record_reports_config_removal_failure`
- Failed move followed by failed close names record: `src/app/integration/write_import_tests.rs::failed_move_and_close_names_record`

## write_new
- Fresh backup contains complete cut text: `src/app/integration/import_restore_tests.rs::import_and_restore_settings` (`pyproject.toml`)
- Existing path causes named error without truncation: `src/app/integration/write_import_tests.rs::failed_import_undoes_only_its_own_writes` (`occupied config`)
- Write a new file with no mode: `src/app/write_new_tests.rs::write_new_rows` (`fresh`)
- Partial write failure leaves no file and names path: `src/app/write_new_tests.rs::write_new_rows` (`short write`)

## write_newer_warnings
- Duplicate engine warns once: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`duplicate`)
- Tested version silent: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`tested`)
- Newer version warns: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`newer`)
- Older version warns: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`older`)
- Unreadable version warns: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`unreadable`)
- No probe stays silent: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`no probe`)
- Warnings retain first occurrence order: `src/app/write_newer_warnings_tests.rs::write_newer_warnings_rows` (`first seen order`)
- Output on stderr reaches the terminal through the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`

## write_problems
- Partial text output keeps the problem line prefix and returns 2: `src/app/write_problems_tests.rs::partial_output_still_returns_2` (`false`)
- Partial JSON output keeps the object prefix and returns 2: `src/app/write_problems_tests.rs::partial_output_still_returns_2` (`true`)
- Text prints each problem and next step with exit two: `src/app/write_problems_tests.rs::text_is_each_problem_line_then_the_next_line`
- Single JSON object includes problems, exit and next: `src/app/write_problems_tests.rs::json_is_the_problems_object_with_exit_and_next_on_one_line`
- ESC, NUL, CR, DEL and U+009B in next path are written as `\u001b`, `\u0000`, `\r`, `\u007f` and `\u009b`, never raw, and parse back: `src/app/write_problems_tests.rs::json_problems_escape_control_characters` (`esc in next path`, `nul in next path`, `cr in next path`, `del in next path`, `csi in next path`)
- Text output passes the escape: `src/app/report_to_tests.rs::control_escape_report_to_both_streams`
- DEL and U+009B in a problem's `what` are written as `\u007f` and `\u009b`, never raw, and parse back: `src/app/write_problems_tests.rs::json_problems_escape_control_characters` (`del in what`, `csi in what`)

## write_state_switch
- By default a linked `.config` refusal ends in ` (override: config_through_link)`: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_config_folder_refused`
- By default a linked `cctao` refusal ends in ` (override: config_through_link)`: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_cctao_folder_refused`
- By default a config file link refusal ends in ` (override: config_through_link)`: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_file_link_refused`
- With `config_through_link`, switching off through `.config` writes the reached config and keeps the link: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_config_folder_off`
- With `config_through_link`, switching on through `cctao` writes the reached config and keeps the link: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_cctao_folder_on`
- With `config_through_link`, switching off writes the reached file and keeps the file link: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_file_link_off`
- With `config_through_link`, switching on writes the reached file and keeps the file link: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_file_link_on`
- Folder at the config path is named and its contents stay intact: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_refuses_folder_and_invalid_utf8` (`folder`)
- Invalid UTF-8 names the config path and leaves its bytes intact: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_refuses_folder_and_invalid_utf8` (`invalid UTF-8`)
- New config enables state with mode `0644`: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_sets_new_mode_and_keeps_existing_mode` (`new config`) (cfg(unix))
- Existing config keeps the mode of the handle its looked open returned when state is enabled, `0600` and `0640` alike: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_sets_new_mode_and_keeps_existing_mode` (`existing config`, `group-readable config`) (cfg(unix))
- Existing config at `04600` ends with its permission bits `0600` and no setuid, setgid or sticky bit: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_sets_new_mode_and_keeps_existing_mode` (`setuid config`) (cfg(unix))
- Temporary write failure names the config path and preserves its contents: `src/home_files/integration/write_state_switch_tests.rs::write_state_switch_reports_temporary_write_failure_at_config_path` (cfg(unix))
- Config swapped after the look is refused: `src/home_files/integration/write_state_switch_tests.rs::switched_refuses_only_a_config_swapped_after_the_look` (`swapped after the look`) (cfg(unix))
- Config looked at after the swap is switched: `src/home_files/integration/write_state_switch_tests.rs::switched_refuses_only_a_config_swapped_after_the_look` (`looked after the swap`) (cfg(unix))
- Existing config is switched and keeps its other bytes: `src/app/integration/state_switch_tests.rs::state_switch_preserves_config_bytes_except_the_state_value` (`insert before table`)
- Missing config and parents are created with `state = false` and LF: `src/app/integration/state_dispatch_tests.rs::state_dispatch_writes_config_under_the_passed_home` (`off`)
- Missing config gets `state = true` and LF when enabled: `src/app/integration/state_dispatch_tests.rs::state_dispatch_writes_config_under_the_passed_home` (`on`)
- Existing config without state gains a top-level key and keeps its other bytes: `src/app/integration/state_switch_tests.rs::state_switch_preserves_config_bytes_except_the_state_value` (`insert before table`)
- Existing state changes without disturbing spacing, comment or savings switch: `src/app/integration/state_switch_tests.rs::state_switch_preserves_config_bytes_except_the_state_value` (`preserve spacing`)
- Linked `.config` is named as the failure and its target stays empty: `src/app/integration/state_switch_tests.rs::state_switch_names_a_linked_folder_without_writing_through_it` (`.config`) (cfg(unix))
- Linked `cctao` directory is named as the failure and its target stays empty: `src/app/integration/state_switch_tests.rs::state_switch_names_a_linked_folder_without_writing_through_it` (`.config/cctao`) (cfg(unix))
- Linked config is named and refused without altering link or target: `src/app/integration/state_switch_tests.rs::state_switch_refuses_a_linked_config_without_writing_through_it` (cfg(unix))
- Invalid TOML leaves the file unchanged and names the config path: `src/app/integration/state_switch_tests.rs::state_switch_refuses_invalid_toml_without_modifying_it`

## write_through_temp
- Replace longer contents with the exact new bytes, passing the requested mode to write_new_file: `src/write_through_temp_tests.rs::write_through_temp_replaces_only_after_a_complete_write` (`replace`)
- Keep the occupied first temporary file and place the new bytes through the next temporary name with the requested mode: `src/write_through_temp_tests.rs::write_through_temp_replaces_only_after_a_complete_write` (`collision`)
- Pass no mode to write_new_file when the caller asks for none: `src/write_through_temp_tests.rs::write_through_temp_replaces_only_after_a_complete_write` (`no mode`)
- Refuse a folder at the destination, name it, and leave it intact: `src/write_through_temp_tests.rs::write_through_temp_replaces_only_after_a_complete_write` (`folder`)
- Name the destination in the rename error: `src/write_through_temp_tests.rs::write_through_temp_replaces_only_after_a_complete_write` (`rename and cleanup fail`)
- A failed temporary write names the destination and leaves the original bytes alone: `src/write_through_temp_tests.rs::write_through_temp_replaces_only_after_a_complete_write` (`write`)
- A failed rename keeps the destination contents and removes the temporary file: `src/app/integration/state_switch_tests.rs::write_through_temp_keeps_destination_and_removes_temp_when_rename_fails`
- A symbolic link at the first temporary name survives untouched and placement succeeds: `tests/install/placement.rs::a_symlink_at_the_first_temp_name_is_not_followed_and_install_moves_on` (cfg(unix))
- When the rename and the temporary file's removal both fail, the rename's error is returned: `src/write_through_temp_tests.rs::write_through_temp_replaces_only_after_a_complete_write` (`rename and cleanup fail`)

## write_usage_error
- A partial write failure is ignored and the bytes written are the start of the usage error: `src/app/write_usage_error_tests.rs::writes_what_then_next_each_on_its_own_line`
- Prefixed error then next step on separate terminated lines: `src/app/write_usage_error_tests.rs::writes_what_then_next_each_on_its_own_line`
- Output on stderr reaches the terminal through the escape: `src/app/run_tests.rs::control_escape_parse_failure_on_stderr`
