# procio

Each pair of entry points shares the conditions under its joint heading. The free functions read the process search environment; the methods take `PathEnv`.

## run

- The process PATH resolves a bare program — `true_exits_zero_with_empty_output`, `exit_codes_are_answers`.
- Windows uses PATHEXT to launch a bare batch program — `pathext_resolves_a_stub_through_run`.

## Procio::run

- The supplied PATH resolves a bare program — `procio_obeys_processes_contract`.
- A full path runs without PATH — `procio_obeys_processes_contract`.
- With empty stdin the echo program returns empty stdout — `procio_obeys_processes_contract`.
- Stdin reaches stdout with stderr separate and a nonzero status intact — `procio_obeys_processes_contract`.
- A missing bare name returns NotFound naming that program — `procio_obeys_processes_contract`.

## run and Procio::run

- Zero exit with no output gives empty byte buffers — `true_exits_zero_with_empty_output`, `exit_codes_are_answers`.
- Nonzero exit is an answer — `false_is_an_answer_not_an_error`, `exit_codes_are_answers`.
- The chosen program receives arguments unchanged — `the_given_program_is_spawned_with_args_as_given`.
- Only a supplied working directory overrides the default — `cwd_is_set_only_when_given`.
- Without changes the child inherits its environment — `no_environment_changes_by_default`.
- Additions win over removals — `removed_names_are_none_and_added_names_have_their_value`.
- The child observes the requested working directory and environment changes — `cwd_env_add_and_env_remove_apply`.
- The last PATH assignment overrides removal and the inherited search path — `the_path_the_child_would_see`.
- Removing PATH without replacement disables bare lookup — `the_path_the_child_would_see`.
- PATH keys ignore case only on Windows — `the_path_the_child_would_see`.
- Empty search entries never authorize a cwd executable — `empty_path_entry_does_not_run_cwd_executable`.
- Windows cannot fall back to a local stub — `bare_name_never_runs_a_stub_from_cwd`.
- Missing bare program gives NotFound with its name — `missing_program_on_path_is_not_found`.
- Missing explicit path gives NotFound with that path — `missing_absolute_path_is_not_found`, `no_such_file_and_not_found_is_not_found`.
- Missing cwd for an existing program gives Spawn — `missing_cwd_with_existing_program_is_spawn`, `no_such_file_for_a_found_program_is_spawn`.
- Other spawn failures preserve the I/O error — `another_error_for_a_missing_program_is_spawn`.
- Stdin bytes reach the child — `every_byte_reaches_the_writer`, `stdin_is_echoed_through_cat`, `stdin_is_read_by_findstr`.
- Finishing input closes the writer — `the_writer_is_dropped_when_done`.
- Early stdin closure is allowed — `a_broken_pipe_is_ok`.
- Other write errors propagate — `another_write_error_is_returned`.
- Output retains all bytes — `reads_everything`.
- Empty streams stay empty — `an_empty_reader_gives_no_bytes`.
- Both pipes drain beyond buffer capacity — `reads_past_a_pipe_buffer`, `large_output_on_both_pipes_does_not_deadlock`.
- Read errors propagate — `a_read_error_is_returned`.
- Deadline polling uses a monotonic clock that advances on sleep — `system_clock_obeys_contract`.
- Pending polls sleep between attempts until the first answer — `an_answer_on_the_third_poll_is_returned_after_three_polls`.
- At zero timeout one pending poll expires immediately — `a_zero_timeout_polls_once_then_gives_none`.
- At zero timeout a ready answer wins — `a_zero_timeout_still_takes_an_answer_from_the_first_poll`.
- Poll failure ends the wait immediately — `a_poll_error_is_returned_at_once`.
- Timeout ends the child and reports the original program and duration — `timeout_kills_and_reaps_the_child`, `timeout_kills_cmd`.
- Timeout ends descendants holding a pipe after child exit — `timeout_kills_a_grandchild_holding_stdout`.
- Unix cleanup targets the process group with SIGKILL — `runs_kill_with_sigkill_to_the_negative_group_id`.
- Group identifiers retain all digits at both bounds — `group_id_one_and_the_largest_are_written_whole`.
- Cleanup uses a fixed search path without timeout, cwd or input — `sets_only_a_fixed_path_and_has_no_timeout_cwd_or_stdin`.

## which

- Finds a program on the process PATH — `which_finds_sh`, `which_finds_cmd`.
- An absent program gives None — `which_misses_an_absent_program`.

## Procio::which

- Finds the executable on the supplied PATH — `procio_obeys_processes_contract`.
- An absent program gives None — `procio_obeys_processes_contract`.
- A plain file gives None — `procio_obeys_processes_contract`.
- An empty name gives None — `procio_obeys_processes_contract`.
- An absent PATH gives None for a bare name — `procio_obeys_processes_contract`.
- A relative search folder gives None — `procio_obeys_processes_contract`.

## which and Procio::which

- The first matching folder wins — `first_dir_on_path_wins`.
- Skip non-executable Unix files — `a_non_executable_file_is_skipped`.
- No executable match gives None — `only_non_executable_files_give_none`.
- Skip directories named like the program — `a_directory_with_the_name_is_not_a_program`.
- Skip missing folders — `a_missing_dir_on_path_is_passed_over`.
- Skip relative, empty and drive-less entries — `entries_that_are_not_absolute_are_skipped`, `which_in_pathext_cases`.
- No PATH gives no bare match — `no_path_gives_none`.
- A separator anywhere makes an explicit path — `a_separator_anywhere_makes_a_path`.
- Check explicit paths as given without PATH or suffix expansion — `a_path_with_a_separator_is_checked_as_given_without_path`, `which_in_pathext_cases`.

## which_in_dir

- Finds an executable in the given folder — `found`, `which_in_dir_cases`.
- Missing name gives None — `not_found`, `which_in_dir_cases`.
- Missing folder gives None — `missing_dir`.
- A directory is not a program — `directory_named_tool`, `which_in_dir_cases`.
- A non-executable file gives None — `non_executable_file`.
- Empty name gives None — `executable_dir_with_empty_name`, `which_in_dir_cases`.
- A separator in the name gives None — `name_with_separator`, `which_in_dir_cases`.
- Relative folder gives None — `relative_dir`, `which_in_dir_cases`.

## Procio::which_in_dir

- The same folder yields the executable found by which — `procio_obeys_processes_contract`.
- Relative folder gives None — `procio_obeys_processes_contract`.
- Empty name gives None — `procio_obeys_processes_contract`.
- A separator in the name gives None — `procio_obeys_processes_contract`, `name_with_separator`.
- A plain file gives None — `procio_obeys_processes_contract`.
- Missing folder gives None — `missing_dir`.
- Missing name gives None — `not_found`.
- A directory is not a program — `directory_named_tool`.

## which, Procio::which, which_in_dir and Procio::which_in_dir

- Off Windows ignore PATHEXT — `platform_extensions`.
- Missing Windows PATHEXT uses .COM, .EXE, .BAT, .CMD in order — `platform_extensions`.
- Windows tries supplied extensions in order — `platform_extensions`, `names_to_try_cases`, `which_in_pathext_cases`.
- Already listed suffixes match without regard to ASCII case — `names_to_try_cases`, `which_in_dir_cases`.
- Skip malformed extensions, defaulting if none remain — `names_to_try_cases`.
- Reject colons in bare Windows names — `names_to_try_cases`.

## has_path_separator

- A bare name has no separator — `a_separator_anywhere_makes_a_path`.
- An empty name has no separator — `a_separator_anywhere_makes_a_path`.
- A leading slash marks a path — `a_separator_anywhere_makes_a_path`.
- An interior slash marks a path — `a_separator_anywhere_makes_a_path`.
- A backslash separates Windows components — `which_in_dir_cases`.

## names_to_try

- Without extension rules try the name unchanged — `names_to_try_cases`.
- Without extension rules a colon is literal — `names_to_try_cases`.
- With extension rules a colon gives no candidates — `names_to_try_cases`.
- Append valid extensions in listed order — `names_to_try_cases`.
- A listed suffix matches regardless of ASCII case and keeps its spelling — `names_to_try_cases`.
- Skip empty items — `names_to_try_cases`.
- Skip dotless items — `names_to_try_cases`.
- Skip a lone dot — `names_to_try_cases`.
- Empty PATHEXT uses .COM, .EXE, .BAT, .CMD in order — `names_to_try_cases`.
- All-invalid PATHEXT uses the same defaults — `names_to_try_cases`.
- Skip items that are not UTF-8, defaulting if none remain — `a_non_utf8_pathext_item_is_skipped`.

## process_path_env

- The process PATH supplies the Unix search folders — `which_finds_sh`.
- The Windows search environment resolves cmd.exe — `which_finds_cmd`.
- Windows lookup finds a batch file by its stem — `which_in_dir_cases`.

## pathext

- Off Windows ignore PATHEXT — `platform_extensions`.
- Missing Windows PATHEXT uses .COM, .EXE, .BAT, .CMD in order — `platform_extensions`.
- Windows uses supplied extensions in order — `platform_extensions`.

## is_executable

- An executable Unix file qualifies — `found`.
- A Unix file without execute bits does not qualify — `non_executable_file`.
- A regular Windows batch file qualifies — `which_in_dir_cases`.
- A directory does not qualify — `a_directory_with_the_name_is_not_a_program`.
- A missing path does not qualify — `a_path_with_a_separator_is_checked_as_given_without_path`.

## first_in_dir

- A matching executable gives its joined path — `found`.
- Windows lookup continues to a matching suffix — `which_in_pathext_cases`.
- No matching candidate gives None — `which_misses_an_absent_program`.
- Missing folder gives None — `missing_dir`.
- A directory is not a program — `directory_named_tool`, `which_in_dir_cases`.
- A non-executable file gives None — `non_executable_file`.

## which_in_dir_with

- Finds an executable in the given folder — `found`, `which_in_dir_cases`.
- Missing name gives None — `not_found`, `which_in_dir_cases`.
- Missing folder gives None — `missing_dir`.
- A directory is not a program — `directory_named_tool`, `which_in_dir_cases`.
- A non-executable file gives None — `non_executable_file`.
- Empty name gives None — `executable_dir_with_empty_name`, `which_in_dir_cases`.
- A separator in the name gives None — `name_with_separator`, `which_in_dir_cases`.
- Relative folder gives None — `relative_dir`, `which_in_dir_cases`.
- On Windows a listed suffix needs no second extension — `which_in_dir_cases`.

## which_with

- Finds the executable on the supplied PATH — `procio_obeys_processes_contract`.
- An absent program gives None — `procio_obeys_processes_contract`.
- A plain file gives None — `procio_obeys_processes_contract`.
- An empty name gives None — `procio_obeys_processes_contract`.
- The first matching folder wins — `first_dir_on_path_wins`.
- Skip non-executable Unix files — `a_non_executable_file_is_skipped`.
- No executable match gives None — `only_non_executable_files_give_none`.
- Skip directories named like the program — `a_directory_with_the_name_is_not_a_program`.
- Skip missing folders — `a_missing_dir_on_path_is_passed_over`.
- Skip relative, empty and drive-less entries — `entries_that_are_not_absolute_are_skipped`, `which_in_pathext_cases`.
- Without PATH a bare name gives None — `no_path_gives_none`.
- An explicit executable path wins over PATH — `a_path_with_a_separator_is_checked_as_given_without_path`.
- An absent explicit path gives None — `a_path_with_a_separator_is_checked_as_given_without_path`.
- An explicit non-executable Unix file gives None — `a_path_with_a_separator_is_checked_as_given_without_path`.
- Windows expands bare names using PATHEXT — `which_in_pathext_cases`.
- Windows never adds suffixes to explicit paths — `which_in_pathext_cases`.

## effective_path

- An untouched PATH keeps the inherited value — `the_path_the_child_would_see`.
- An absent PATH stays absent when unrelated variables change — `the_path_the_child_would_see`.
- A PATH assignment replaces the inherited value — `the_path_the_child_would_see`.
- The last of multiple PATH assignments wins — `the_path_the_child_would_see`.
- Removal without replacement gives no PATH — `the_path_the_child_would_see`.
- A replacement wins over removal — `the_path_the_child_would_see`.
- PATH keys ignore case only on Windows — `the_path_the_child_would_see`.

## command_from

- The chosen program receives arguments unchanged — `the_given_program_is_spawned_with_args_as_given`.
- An omitted cwd leaves the working directory unset — `cwd_is_set_only_when_given`.
- A supplied cwd selects the working directory — `cwd_is_set_only_when_given`.
- Without changes the child inherits its environment — `no_environment_changes_by_default`.
- Removed variables have no value — `removed_names_are_none_and_added_names_have_their_value`.
- Added variables retain their values — `removed_names_are_none_and_added_names_have_their_value`.
- Additions win over removals — `removed_names_are_none_and_added_names_have_their_value`.
- The child receives piped stdin and returns separate stdout and stderr — `procio_obeys_processes_contract`.
- A timed Unix child starts a separately killable group — `timeout_kills_a_grandchild_holding_stdout`.
- On unix the child's argument zero is the name the caller gave, not the resolved path — `a_bare_name_keeps_the_callers_name_as_argument_zero`.

## spawn_error

- A missing program and a NotFound I/O error give NotFound naming the program — `no_such_file_and_not_found_is_not_found`.
- For a found program a NotFound I/O error stays in Spawn — `no_such_file_for_a_found_program_is_spawn`.
- A different I/O error stays in Spawn even for a missing program — `another_error_for_a_missing_program_is_spawn`.

## spawn_reader

- Output retains all bytes — `reads_everything`.
- Empty streams stay empty — `an_empty_reader_gives_no_bytes`.
- Data larger than a pipe buffer survives intact — `reads_past_a_pipe_buffer`.
- Read errors propagate — `a_read_error_is_returned`.

## spawn_writer

- All input bytes reach the writer — `every_byte_reaches_the_writer`.
- Empty input reaches EOF without sending bytes — `procio_obeys_processes_contract`.
- Finishing input closes the writer — `the_writer_is_dropped_when_done`.
- Early stdin closure is allowed — `a_broken_pipe_is_ok`.
- Other write errors propagate — `another_write_error_is_returned`.

## wait_deadline

- Pending polls sleep between attempts until the first answer — `an_answer_on_the_third_poll_is_returned_after_three_polls`.
- At zero timeout one pending poll expires immediately — `a_zero_timeout_polls_once_then_gives_none`.
- At zero timeout a ready answer wins — `a_zero_timeout_still_takes_an_answer_from_the_first_poll`.
- Poll failure ends the wait immediately — `a_poll_error_is_returned_at_once`.
- A pending child expires after a positive timeout — `timeout_kills_and_reaps_the_child`.
- A timeout past the clock's range polls every step until an answer — `a_deadline_past_the_clock_range_keeps_polling_until_an_answer`.
- A remaining time shorter than the poll step is slept exactly, then the wait expires — `a_remaining_time_shorter_than_the_poll_step_is_slept_exactly`.

## kill_group_cmd

- Unix cleanup targets the process group with SIGKILL — `runs_kill_with_sigkill_to_the_negative_group_id`.
- Group 1 becomes -1 — `group_id_one_and_the_largest_are_written_whole`.
- The largest group becomes -4294967295 — `group_id_one_and_the_largest_are_written_whole`.
- Cleanup uses a fixed search path without timeout, cwd or input — `sets_only_a_fixed_path_and_has_no_timeout_cwd_or_stdin`.

## Tree::start

- Unix tracks the group even after the direct child exits — `timeout_kills_a_grandchild_holding_stdout`.
- Windows starts a timed command in a job — `timeout_kills_cmd`.
- The Windows child can run to completion after job setup — `large_output_on_both_pipes_does_not_deadlock`.

## Tree::kill

- A Unix timeout leaves no running grandchild holding stdout — `timeout_kills_a_grandchild_holding_stdout`.
- A Windows timeout ends descendants in the job — `timeout_kills_a_grandchild_holding_stdout`.

## create_job

- Windows creates a job for a timed command — `timeout_kills_cmd`.
- A null handle from `CreateJobObjectW` is an error; `run_with` stops the child and gives `ProcError::Spawn` — `stopped_cases`.

## assign_to_job

- The assigned Windows child and its descendants share the job — `timeout_kills_a_grandchild_holding_stdout`.
- A zero BOOL is the thread's last OS error — `checked_cases`; `run_with` stops the child and gives `ProcError::Spawn` — `stopped_cases`.

## terminate_job

- Terminating the job stops a grandchild holding stdout — `timeout_kills_a_grandchild_holding_stdout`.
- A zero BOOL from TerminateJobObject is the thread's last OS error — `checked_cases`; `Tree::kill` drops it, so a timeout still ends as `ProcError::TimedOut` — `wait_bounded_cases`.

## resume_threads_of

- The suspended Windows command resumes and writes both output streams — `large_output_on_both_pipes_does_not_deadlock`.
- `ResumeThread` returning `u32::MAX` gives the last OS error — `resume_outcome_cases`.
- Finding no child thread is an error — `resumed_cases`.
- On either failure `run_with` stops the child and gives `ProcError::Spawn` — `stopped_cases`.

## run_with

- The supplied PATH resolves a bare program — `procio_obeys_processes_contract`.
- A full path runs without PATH — `procio_obeys_processes_contract`.
- With empty stdin the echo program returns empty stdout — `procio_obeys_processes_contract`.
- Stdin reaches stdout with stderr separate and a nonzero status intact — `procio_obeys_processes_contract`.
- Zero exit with no output gives empty byte buffers — `true_exits_zero_with_empty_output`, `exit_codes_are_answers`.
- Nonzero exit is an answer — `false_is_an_answer_not_an_error`, `exit_codes_are_answers`.
- The child observes the requested working directory and environment changes — `cwd_env_add_and_env_remove_apply`.
- Empty search entries never authorize a cwd executable — `empty_path_entry_does_not_run_cwd_executable`.
- Windows cannot fall back to a local stub — `bare_name_never_runs_a_stub_from_cwd`.
- Missing bare program gives NotFound with its name — `missing_program_on_path_is_not_found`.
- Missing explicit path gives NotFound with that path — `missing_absolute_path_is_not_found`, `no_such_file_and_not_found_is_not_found`.
- Missing cwd for an existing program gives Spawn — `missing_cwd_with_existing_program_is_spawn`, `no_such_file_for_a_found_program_is_spawn`.
- Both pipes drain beyond buffer capacity — `reads_past_a_pipe_buffer`, `large_output_on_both_pipes_does_not_deadlock`.
- A failed `wait` or `try_wait` triggers child cleanup and returns `ProcError::Spawn` — `wait_child_cases`, `wait_bounded_cases`.
- Joining a pipe reader or writer that panicked gives `ProcError::Spawn` — `joined_outcome_cases`, `spawn_failed_cases`.
- Timeout ends the child and reports the original program and duration — `timeout_kills_and_reaps_the_child`, `timeout_kills_cmd`.
- Timeout ends descendants holding a pipe after child exit — `timeout_kills_a_grandchild_holding_stdout`.

## checked

- Zero gives the last OS error — `checked_cases`.
- Any nonzero value succeeds — `checked_cases`.

## resume_outcome

- `u32::MAX` gives the last OS error — `resume_outcome_cases`.
- Every smaller suspend count succeeds — `resume_outcome_cases`.

## resumed

- Finding a child thread succeeds — `resumed_cases`.
- Finding none reports that no child thread could be resumed — `resumed_cases`.

## ChildProcess::wait

- Waiting on a child returns its exit status — `exit_codes_are_answers`.

## ChildProcess::try_wait

- Polling a timed child reports its exit when ready — `large_output_on_both_pipes_does_not_deadlock`.

## ChildProcess::kill

- Cleanup requests termination of the child — `timeout_kills_and_reaps_the_child`.

## spawn_failed

- Spawn carries the original program and I/O error — `spawn_failed_cases`.

## stop

- A supplied tree is killed before reaping the child — `timeout_kills_a_grandchild_holding_stdout`.
- The child is killed and waited on even when killing fails — `stop_cases`.

## stopped

- Cleanup precedes returning Spawn with the original error even if cleanup fails — `stopped_cases`.

## wait_child

- A completed child gives its status without cleanup — `wait_child_cases`.
- A failed wait stops the child and gives Spawn — `wait_child_cases`.

## wait_bounded

- A failed poll stops the child and gives Spawn — `wait_bounded_cases`.
- A running child at the deadline is stopped and gives TimedOut with the original program and duration — `wait_bounded_cases`.
- Open pipes at the deadline still give TimedOut after child exit — `wait_bounded_cases`.
- A ready status with finished pipes returns without cleanup — `wait_bounded_cases`.

## joined_outcome

- A successful join returns the pipe value — `joined_outcome_cases`.
- A pipe I/O error is preserved — `joined_outcome_cases`.
- A thread panic becomes an I/O error — `joined_outcome_cases`.

## Choices

Chose: On Windows a `PathEnv` with no PATHEXT uses the default list .COM, .EXE, .BAT, .CMD. (test: `pathext_tests::platform_extensions`)

Chose: procio keeps its own private system clock, since procio may depend on nothing but ports. (test: `system_clock_obeys_contract`)
