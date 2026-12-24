# procio

Each pair of entry points shares the conditions under its joint heading. The free functions read the process search environment; the methods take `PathEnv`. Every run takes a Clock: `run(cmd, clock)`, `Procio(clock)`.

## run

- The process PATH resolves a bare program — `true_exits_zero_with_empty_output`, `exit_codes_are_answers`.
- Windows uses PATHEXT to launch a bare batch program — `pathext_resolves_a_stub_through_run`.
- A missing bare program on the process PATH gives NotFound with its name — `missing_program_on_path_is_not_found`.

## Procio::run (Procio(clock) waits on the clock it holds)

- A program that does not end within `cmd.timeout` gives `TimedOut` naming the program, with `after` equal to the timeout — `procio_obeys_processes_contract`.
- On unix a child killed by a signal gives `Ok` with `code: None` — `procio_obeys_processes_contract`.
- Stderr is captured in full: a program copying stdin to stderr returns those bytes on stderr with empty stdout — `procio_obeys_processes_contract`.
- The supplied PATH resolves a bare program — `procio_obeys_processes_contract`.
- A full path runs without PATH — `procio_obeys_processes_contract`.
- With empty stdin the echo program returns empty stdout — `procio_obeys_processes_contract`.
- Stdin reaches stdout and a nonzero status is intact — `procio_obeys_processes_contract`.
- Stdout and stderr are read as separate streams — `large_output_on_both_pipes_does_not_deadlock`.
- A missing bare name returns NotFound naming that program — `procio_obeys_processes_contract`.
- Removing PATH through `env_remove` gives NotFound — `procio_obeys_processes_contract`.
- A PATH set through `env` finds the program with no process PATH — `procio_obeys_processes_contract`.
- A missing full path gives NotFound naming that path — `procio_obeys_processes_contract`.
- An existing non-executable file or folder run by path gives `Spawn` naming that path, with `PermissionDenied` on unix — `procio_obeys_processes_contract`.
- A relative program with a separator runs from the child’s `cwd` (`./x`, `dir/x`) — `procio_obeys_processes_contract`.
- A missing relative path gives `NotFound` naming the original program — `procio_obeys_processes_contract`.
- `../<dir>/x` from the child’s `cwd` and an absolute `<folder>/../<dir>/x` both run the program — `procio_obeys_processes_contract`.
- A program below a plain file (`plain.txt/x`) gives `NotFound` naming the program — `procio_obeys_processes_contract`.
- On unix a program below the mode-000 `ProcessesScenario::locked_folder` gives `Spawn` naming the program with `PermissionDenied` — `procio_obeys_processes_contract`.
- On Windows PATHEXT `.cmd` runs a program stored as `.CMD` — `procio_obeys_processes_contract`.
- On Windows a full path without its extension gives `NotFound` naming that path when only the `.CMD` file exists — `procio_obeys_processes_contract`.

## run(cmd, clock) and Procio(clock).run

- Zero exit with no output gives empty byte buffers — `true_exits_zero_with_empty_output`, `exit_codes_are_answers`.
- Nonzero exit is an answer — `procio_obeys_processes_contract`, `exit_codes_are_answers`.
- The chosen program receives arguments unchanged — `the_given_program_is_spawned_with_args_as_given`.
- On unix arguments holding shell metacharacters, quotes, spaces and a newline reach the child unchanged — `arguments_reach_the_child_unchanged`; on unix and Windows a program that is not a shell receives `$VAR`, `%X%`, `;`, `&&`, `|`, `&`, backquote and `$( )` arguments literal, and no second command runs — `arguments_reach_a_program_unexpanded`.
- On Windows a `.cmd` program given an argument holding a line feed gives `Spawn` naming the program with `InvalidInput`, and runs nothing — `a_batch_argument_std_refuses_is_spawn`.
- Only a supplied working directory overrides the default — `cwd_is_set_only_when_given`.
- Without changes no environment change is recorded, and the child sees PATH as the caller has it — `no_environment_changes_by_default`, `an_untouched_path_is_inherited`.
- Additions win over removals — `removed_names_are_none_and_added_names_have_their_value`.
- The child observes the requested working directory and environment changes — `cwd_env_add_and_env_remove_apply`.
- The last PATH assignment overrides removal and the inherited search path — `program_path::effective_path_tests::the_path_the_child_would_see`.
- Removing PATH without replacement disables bare lookup — `program_path::effective_path_tests::the_path_the_child_would_see`.
- PATH keys ignore case only on Windows — `program_path::effective_path_tests::the_path_the_child_would_see`.
- Empty search entries never authorize a cwd executable — `empty_path_entry_does_not_run_cwd_executable`, `bare_name_never_runs_a_stub_from_cwd`.
- Windows cannot fall back to a local stub — `bare_name_never_runs_a_stub_from_cwd`.
- Missing bare program gives NotFound with its name — `procio_obeys_processes_contract`.
- Missing explicit path gives NotFound with that path — `procio_obeys_processes_contract`.
- Missing cwd for an existing program gives Spawn — `missing_cwd_with_existing_program_is_spawn`.
- Spawn failures give `Spawn` with the original program and I/O error, even for a `NotFound` I/O error — `spawn_failed_cases`.
- Stdin bytes reach the child — `procio_obeys_processes_contract`, `stdin_is_read_by_findstr`.
- Finishing input closes the writer — `the_writer_is_dropped_when_done`.
- Early stdin closure is allowed — `a_broken_pipe_is_ok`.
- Other write errors propagate — `another_write_error_is_returned`.
- Output retains all bytes — `reads_everything`.
- Empty streams stay empty — `an_empty_reader_gives_no_bytes`.
- Both pipes drain beyond buffer capacity — `reads_past_a_pipe_buffer`, `large_output_on_both_pipes_does_not_deadlock`.
- Without a timeout the run waits as long as a pipe stays open and returns what was written to it — `an_untimed_run_waits_while_a_pipe_stays_open`.
- Read errors propagate — `a_read_error_is_returned`.
- Deadline polling waits on the caller's Clock, and each sleep advances its elapsed time — `an_answer_on_the_third_poll_is_returned_after_three_polls`, `a_zero_timeout_polls_once_then_gives_none`; the system clock's contract is host's `system_clock_obeys_contract`.
- Pending polls sleep between attempts until the first answer — `an_answer_on_the_third_poll_is_returned_after_three_polls`.
- At zero timeout one pending poll expires immediately — `a_zero_timeout_polls_once_then_gives_none`.
- At zero timeout a ready answer wins — `a_zero_timeout_still_takes_an_answer_from_the_first_poll`.
- Poll failure ends the wait immediately — `a_poll_error_is_returned_at_once`.
- Timeout ends the child and reports the original program and duration — `timeout_kills_and_reaps_the_child` (unix), `timeout_kills_cmd` (Windows).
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
- The bare name `plain.txt` gives None — `procio_obeys_processes_contract`.
- A plain file by full path gives None on unix and the path on Windows — `procio_obeys_processes_contract`.
- On Windows PATHEXT `.cmd` finds the `.CMD` program and returns the `.cmd` spelling — `procio_obeys_processes_contract`.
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
- A separator anywhere makes an explicit path — `a_separator_anywhere_makes_a_path`, `a_path_with_a_separator_is_checked_as_given_without_path`.
- Check explicit paths as given without PATH or suffix expansion — `a_path_with_a_separator_is_checked_as_given_without_path`, `which_in_pathext_cases`.

## which_in_dir

- Finds an executable in the given folder — `found`, `which_in_dir_cases`.
- Missing name gives None — `not_found`, `which_in_dir_cases`.
- Missing folder gives None — `missing_dir`, `which_in_dir_cases`.
- A directory is not a program — `directory_named_tool`, `which_in_dir_cases`.
- A non-executable file gives None — `non_executable_file`.
- Empty name gives None — `which_in_dir_cases` (Windows): its folder holds `.EXE`, so only the empty-name guard gives None.
- A separator in the name gives None — `name_with_separator`, `which_in_dir_cases`.
- Relative folder gives None — `relative_dir`, `which_in_dir_cases`.

## Procio::which_in_dir

- The same folder yields the executable found by which — `procio_obeys_processes_contract`.
- Relative folder gives None — `procio_obeys_processes_contract`.
- Empty name gives None — `procio_obeys_processes_contract`.
- A separator in the name gives None — `procio_obeys_processes_contract`, `name_with_separator`.
- A plain file gives None — `procio_obeys_processes_contract`.
- Missing folder gives None — `procio_obeys_processes_contract`, `missing_dir`.
- Missing name gives None — `not_found`, `which_in_dir_cases`.
- A directory is not a program — `directory_named_tool`, `which_in_dir_cases`.

## which, Procio::which, which_in_dir and Procio::which_in_dir

- Off Windows ignore PATHEXT — `program_path::pathext_tests::platform_extensions`.
- Missing Windows PATHEXT uses .COM, .EXE, .BAT, .CMD in order — `program_path::pathext_tests::platform_extensions`.
- Windows tries supplied extensions in order — `program_path::pathext_tests::platform_extensions`, `program_path::names_to_try_tests::names_to_try_cases`, `which_in_pathext_cases`.
- Already listed suffixes match without regard to ASCII case — `program_path::names_to_try_tests::names_to_try_cases`, `which_in_dir_cases`.
- Skip malformed extensions, defaulting if none remain — `program_path::names_to_try_tests::names_to_try_cases`.
- Reject colons in bare Windows names — `program_path::names_to_try_tests::names_to_try_cases`.

## has_path_separator

- A bare name has no separator — `a_separator_anywhere_makes_a_path`.
- An empty name has no separator — `a_separator_anywhere_makes_a_path`.
- A leading slash marks a path — `a_separator_anywhere_makes_a_path`.
- An interior slash marks a path — `a_separator_anywhere_makes_a_path`.
- A backslash separates components on Windows only; on unix it is part of the name — `a_separator_anywhere_makes_a_path`.

## process_path_env

- The process PATH supplies the Unix search folders — `which_finds_sh`.
- The Windows search environment resolves cmd.exe — `which_finds_cmd`.
- Windows lookup finds a batch file by its stem — `which_in_dir_cases`.

## is_executable

- An executable Unix file qualifies — `found`.
- A Unix file without execute bits does not qualify — `non_executable_file`.
- A regular Windows batch file qualifies — `which_in_dir_cases`.
- A directory does not qualify — `a_directory_with_the_name_is_not_a_program`.
- A missing path does not qualify — `a_path_with_a_separator_is_checked_as_given_without_path`.

## first_in_dir

- A matching executable gives its joined path — `found`, `which_in_dir_cases`.
- Windows lookup continues to a matching suffix — `which_in_pathext_cases`.
- No matching candidate gives None — `which_misses_an_absent_program`.
- Missing folder gives None — `missing_dir`, `a_missing_dir_on_path_is_passed_over`.
- A directory is not a program — `directory_named_tool`, `which_in_dir_cases`.
- A non-executable file gives None — `non_executable_file`.

## which_in_dir_with

- Finds an executable in the given folder — `found`, `which_in_dir_cases`.
- Missing name gives None — `not_found`, `which_in_dir_cases`.
- Missing folder gives None — `missing_dir`, `procio_obeys_processes_contract`.
- A directory is not a program — `directory_named_tool`, `which_in_dir_cases`.
- A non-executable file gives None — `non_executable_file`.
- Empty name gives None — `which_in_dir_cases` (Windows): its folder holds `.EXE`, so only the empty-name guard gives None.
- A separator in the name gives None — `name_with_separator`, `which_in_dir_cases`.
- Relative folder gives None — `relative_dir`, `which_in_dir_cases`.
- On Windows a listed suffix needs no second extension — `which_in_dir_cases`.

## which_with

- Finds the executable on the supplied PATH — `procio_obeys_processes_contract`.
- An absent program gives None — `procio_obeys_processes_contract`.
- The bare name `plain.txt` gives None — `procio_obeys_processes_contract`.
- A plain file by full path gives None on unix and the path on Windows — `procio_obeys_processes_contract`.
- On Windows PATHEXT `.cmd` finds the `.CMD` program and returns the `.cmd` spelling — `procio_obeys_processes_contract`.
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

## command_from

- The command uses the supplied program path and keeps the arguments unchanged — `the_given_program_is_spawned_with_args_as_given`.
- An omitted cwd leaves the working directory unset — `cwd_is_set_only_when_given`.
- A supplied cwd selects the working directory — `cwd_is_set_only_when_given`.
- Without changes no environment change is recorded, and the child sees PATH as the caller has it — `no_environment_changes_by_default`, `an_untouched_path_is_inherited`.
- Removed variables have no value — `removed_names_are_none_and_added_names_have_their_value`.
- Added variables retain their values — `removed_names_are_none_and_added_names_have_their_value`.
- Additions win over removals — `removed_names_are_none_and_added_names_have_their_value`.
- The child receives piped stdin and returns separate stdout and stderr — `procio_obeys_processes_contract`, `large_output_on_both_pipes_does_not_deadlock`.
- A timed Unix child starts a separately killable group — `timeout_kills_a_grandchild_holding_stdout`.
- An untimed Unix child stays in the caller's process group — `an_untimed_child_stays_in_the_callers_process_group`.
- On unix the child's argument zero is the name the caller gave, not the resolved path — `a_bare_name_keeps_the_callers_name_as_argument_zero`.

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
- Windows starts a timed command in a job — `timeout_kills_a_grandchild_holding_stdout`.
- The Windows child can run to completion after job setup — `large_output_on_both_pipes_does_not_deadlock`.

## Tree::kill

- On unix the group kill runs on the caller's clock; on Windows the clock goes unused and the job is terminated — `tree_kill_cases`.
- A tree started for pid 0 has no group, and killing it does nothing — `tree_kill_cases` (unix).
- A Unix timeout leaves no running grandchild holding stdout — `timeout_kills_a_grandchild_holding_stdout`.
- A Windows timeout ends descendants in the job — `timeout_kills_a_grandchild_holding_stdout`.

## Real::kill_group

- On unix the group of a timed child is sent SIGKILL through `run_with` — `timeout_kills_a_grandchild_holding_stdout`.
- On unix a group kill that finds no process is dropped, and the run still ends `ProcError::TimedOut` — `a_failed_group_kill_still_times_out`.

## Real::create_job

- Windows gives a timed command a new job object — `timeout_kills_a_grandchild_holding_stdout`.

## Real::assign

- The Windows child goes into the job it is given — `timeout_kills_a_grandchild_holding_stdout`.

## Real::terminate

- Every process in the job is ended — `timeout_kills_a_grandchild_holding_stdout`.

## Real::resume_threads_of

- The suspended Windows child resumes — `large_output_on_both_pipes_does_not_deadlock`.

## Real::reader

- Each output pipe drains on its own thread — `large_output_on_both_pipes_does_not_deadlock`.

## Real::writer

- Stdin bytes reach the child and the pipe closes — `procio_obeys_processes_contract`.

## create_job

- Windows creates a job for a timed command — `timeout_kills_a_grandchild_holding_stdout`.
- A null handle from `CreateJobObjectW` is an error — `job_from_cases`.

## assign_to_job

- The assigned Windows child and its descendants share the job — `timeout_kills_a_grandchild_holding_stdout`.
- A zero BOOL is the thread's last OS error — `assign_to_job_cases`, `checked_cases`.

## terminate_job

- Terminating the job stops a grandchild holding stdout — `timeout_kills_a_grandchild_holding_stdout`.
- A zero BOOL from TerminateJobObject is the thread's last OS error — `terminate_job_cases`, `checked_cases`; `Tree::kill` drops it, so a timeout still ends as `ProcError::TimedOut` — `a_failed_terminate_still_times_out`.

## resume_threads_of

- The suspended Windows command resumes and writes both output streams — `large_output_on_both_pipes_does_not_deadlock`.
- `ResumeThread` returning `u32::MAX` gives the last OS error — `resume_outcome_cases`.
- Finding no child thread is an error — `resumed_cases`.

## run_with

- On Windows, when creating the job, assigning the child to it or resuming its threads fails, `run_with` gives `ProcError::Spawn` — `run_with_os_failure_cases`.
- For a program containing a separator, `program_at` bases the path on the child’s working directory and preserves `..` — `program_path::program_at_tests::program_starts_from_the_child_folder`.
- For a relative program with a relative or absent `cwd`, `separator_program` propagates a current-folder error — `program_path::separator_program_tests::only_relative_bases_need_the_current_folder`.
- Only `NotFound` and `NotADirectory` from the metadata read count as absence in `found` — `program_path::found_tests::only_absence_errors_mean_not_found`.
- The supplied PATH resolves a bare program — `procio_obeys_processes_contract`.
- A full path runs without PATH — `procio_obeys_processes_contract`.
- With empty stdin the echo program returns empty stdout — `procio_obeys_processes_contract`.
- Stdin reaches stdout and a nonzero status is intact — `procio_obeys_processes_contract`.
- Stdout and stderr are read as separate streams — `large_output_on_both_pipes_does_not_deadlock`.
- Zero exit with no output gives empty byte buffers — `true_exits_zero_with_empty_output`, `exit_codes_are_answers`.
- Nonzero exit is an answer — `procio_obeys_processes_contract`, `exit_codes_are_answers`.
- The child observes the requested working directory and environment changes — `cwd_env_add_and_env_remove_apply`.
- Empty search entries never authorize a cwd executable — `empty_path_entry_does_not_run_cwd_executable`, `bare_name_never_runs_a_stub_from_cwd`.
- Windows cannot fall back to a local stub — `bare_name_never_runs_a_stub_from_cwd`.
- Missing bare program gives NotFound with its name — `procio_obeys_processes_contract`.
- Missing explicit path gives NotFound with that path — `procio_obeys_processes_contract`.
- Missing cwd for an existing program gives Spawn — `missing_cwd_with_existing_program_is_spawn`.
- Both pipes drain beyond buffer capacity — `reads_past_a_pipe_buffer`, `large_output_on_both_pipes_does_not_deadlock`.
- A failed `wait` or `try_wait` triggers child cleanup and returns `ProcError::Spawn` — `wait_child_cases`, `wait_bounded_cases`.
- Joining a pipe reader or writer that panicked gives `ProcError::Spawn` — `run_with_pipe_panic_cases`.
- Timeout ends the child and reports the original program and duration — `timeout_kills_and_reaps_the_child` (unix), `timeout_kills_cmd` (Windows).
- Timeout ends descendants holding a pipe after child exit — `timeout_kills_a_grandchild_holding_stdout`.

## run_child

- If a standard stream is not piped, `run_child` kills the child and waits for it, with or without a timeout — `run_child_cases` (Unix).
- On Windows, if `timed_tree` fails to start the tree because job creation fails, `run_child` kills the child and waits for it — `run_child_cases` (Windows).

## checked

- Zero gives the error from its last-error source — `checked_cases`.
- Any nonzero value succeeds — `checked_cases`.

## resume_outcome

- `u32::MAX` gives the error from its last-error source — `resume_outcome_cases`.
- Every smaller suspend count succeeds — `resume_outcome_cases`.

## job_from

- A null handle gives the error from its last-error source — `job_from_cases`.

## timed_tree

- Without a timeout no tree starts and the child is left alone — `timed_tree_cases`.
- A started tree is returned and the child is left alone — `timed_tree_cases`.
- On Windows, when starting the tree fails, the child is killed and waited and the error is `ProcError::Spawn` — `timed_tree_cases`.

## resumed

- Finding a child thread succeeds — `resumed_cases`.
- Finding none reports that no child thread could be resumed — `resumed_cases`.

## ChildProcess::id

- On Unix, the timed tree starts with the child’s ID and uses it to kill the process group — `run_child_cases` (Unix, `timeout`).

## ChildProcess::raw_handle

- On Windows, the tree uses the child’s process handle to assign it to the job so a timeout also ends its descendants — `timeout_kills_a_grandchild_holding_stdout` (Windows).

## ChildProcess::take_pipes

- A piped `Child` supplies stdin, stdout and stderr; the echo program returns its input on stdout with empty stderr — `procio_obeys_processes_contract`.
- If `take_pipes` gives no streams, `run_child` kills and waits for the child and reports `a standard stream was not piped` — `run_child_cases` (stand-in child).

## ChildProcess::wait

- Waiting on a child returns its exit status — `procio_obeys_processes_contract`, `exit_codes_are_answers`.

## ChildProcess::try_wait

- Polling a timed child reports its exit when ready — `large_output_on_both_pipes_does_not_deadlock`.

## ChildProcess::kill

- Cleanup requests termination of the child — `child_kill_ends_the_child`.

## spawn_failed

- Spawn carries the original program and I/O error — `spawn_failed_cases`.

## stop

- A supplied tree is killed before the child is killed and reaped — `stop_kills_the_tree_before_the_child`, `timeout_kills_a_grandchild_holding_stdout`.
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
