# ports-fakes: conditions

Each contract suite is a public generic fn run on each implementation; here it runs on the fake, so each condition below is checked on the fake by the named test and on each real implementation by that implementation's own run of the suite.

## processes_contract

- `run`: Running `echo-back` by name echoes `hello\n` from stdin to stdout. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: Stderr is empty for `echo-back`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: A program that does not end within `cmd.timeout` gives `TimedOut` naming the program, with `after` equal to the timeout. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: On unix a child killed by a signal gives `Ok` with `code: None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: Stderr is captured in full: a program copying stdin to stderr returns those bytes on stderr with empty stdout. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: Exit code 3 is returned as output, not an error. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: A missing program gives `NotFound` naming that program. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: A full path works without PATH and returns code 3. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: With empty stdin the full-path invocation returns empty stdout. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: Removing PATH through `env_remove` gives `NotFound` naming the program, even with the process PATH set. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: A PATH set through `env` finds the program with no process PATH; it echoes stdin and returns code 3. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: A missing full path gives `NotFound` naming that path. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which`: The executable's parent is the absolute PATH folder. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which`: Its file stem is `echo-back`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which`: A missing program gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which`: The bare name `plain.txt` gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which`: A registered plain file by full path gives `None` on unix and the path on Windows. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which` (Windows): PATHEXT `.cmd` matches `.CMD` without regard to ASCII case and returns the `.cmd` spelling. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run` (Windows): PATHEXT `.cmd` runs the registered `.CMD` program. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which`: An empty name gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which`: Absent PATH gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which`: A relative PATH entry gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: A relative program with a separator joins onto the command’s `cwd` (`./x`, `dir/x`). (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: A missing path with no registered entry at or below it gives `NotFound` naming the original program. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: A registered file without an answer or a folder containing a registered path gives `Spawn` naming the path, with `PermissionDenied` on unix. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which_in_dir`: The absolute folder yields the same executable path as `which`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which_in_dir`: A relative folder gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which_in_dir`: A missing folder gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which_in_dir`: An empty name gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which_in_dir`: A name containing `/` gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which_in_dir`: A non-executable file gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which` (Windows): The default PATHEXT finds `echo-back.CMD`, by exactly that file name. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which` (Windows): The name with its extension finds the same path. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `which`, `which_in_dir`, `run` (Windows): A PATHEXT of `.EXE` alone finds nothing; `run` gives `NotFound`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)

## separator_rows

- `run` (Windows): A full path without its extension gives `NotFound` naming that path when only `echo-back.CMD` exists, and when only `exe-only.exe` exists; Windows never adds suffixes to explicit paths. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: A program below a plain file (`plain.txt/x`) gives `NotFound` naming the program. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run`: `../<dir>/x` from the child’s `cwd` and an absolute `<folder>/../<dir>/x` both find the registered program. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run` (unix): A program below `ProcessesScenario::locked_folder` gives `Spawn` naming that program with `PermissionDenied`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)

## FakeProcesses::new

- Starts the process fixture. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)

## FakeProcesses::with_program

- Registers the echo program. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)

## FakeProcesses::with_file

- Registers a file without a program answer. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)

## FakeProcesses::with_hang

- A registered hang gives `TimedOut` naming `cmd.program` with `after` equal to `cmd.timeout`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)

## FakeProcesses::with_unreadable_folder

- On unix an unregistered program below the marked folder gives `Spawn` with `PermissionDenied` rather than `NotFound`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)

## program_path::folded

- The fake resolves `..` in a program path relative to the child’s working directory or in an absolute path without a working directory. `program_path::folded` keeps leading `..` in relative paths, including after a bare Windows drive prefix, but never climbs above a root. (test: `processes::processes_contract_tests::fake_processes_obey_contract`, `program_path::folded_tests::folds_dot_components_by_text`)

## clock_contract

- `now`: Successive readings never go backwards. (test: `clock::clock_contract_tests::fake_clock_obeys_contract`)
- `sleep`: Sleeping for 20 ms advances `now` by at least 20 ms. (test: `clock::clock_contract_tests::fake_clock_obeys_contract`)
- `sleep`: Sleeping for zero returns without moving `now` backwards. (test: `clock::clock_contract_tests::fake_clock_obeys_contract`)
- `wall_secs`: The reading exceeds 1,600,000,000 Unix seconds. (test: `clock::clock_contract_tests::fake_clock_obeys_contract`)
- `wall_secs`: The reading does not decrease after a 20 ms sleep. (test: `clock::clock_contract_tests::fake_clock_obeys_contract`)

## FakeClock::new

- Wall time starts at the supplied `1_700_000_000` Unix seconds. (test: `clock::clock_contract_tests::fake_clock_sleep_advances_elapsed_and_wall_time`)
- `now` starts at zero. (test: `clock::clock_contract_tests::fake_clock_sleep_advances_elapsed_and_wall_time`)

## FakeClock::sleep

- `sleep(2 s)` advances `now` to exactly 2 s. (test: `clock::clock_contract_tests::fake_clock_sleep_advances_elapsed_and_wall_time`)
- `wall_secs` advances to `1_700_000_002`. (test: `clock::clock_contract_tests::fake_clock_sleep_advances_elapsed_and_wall_time`)

## FakeFiles::with_reparse_point

- Marks a path as a reparse point on every platform. Unmarked paths default to false. (test: `files::fake_files_with_reparse_point_tests::reparse_point_follows_the_selected_entry`)
- `read_link_info` returns the entry’s own mark and `read_info` returns the target’s mark. (test: `files::fake_files_with_reparse_point_tests::reparse_point_follows_the_selected_entry`)
- The mark stays with the entry through a rename and is cleared when the entry is removed or replaced. (test: `files::fake_files_with_reparse_point_tests::reparse_point_rename_keeps_mark_on_entry`, `files::fake_files_with_reparse_point_tests::reparse_point_rename_over_marked_link_clears_mark`, `files::fake_files_with_reparse_point_tests::reparse_point_remove_then_make_clears_mark`)
- A mark set before its entry exists is dropped when a builder, `write_new_file`, `make_dir` or `append` creates the entry; `make_temp_dir` and `make_temp_file` names are generated, so no mark is set on them before they exist. Mark an entry after making it. (test: `files::fake_files_with_reparse_point_tests::reparse_point_mark_before_entry_is_dropped_on_creation`)

## files_contract

Every maker the files suite is given hands back an absolute folder; the suite asserts `resolve_dir` against it as given. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

- The same scenario checks `FakeFiles` and `Disk`, including rename and append on both and identity and modes on unix. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `files_contract` takes `reparse_real`: true for the fake on every platform and for `Disk` only on Windows. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `FilesScenario.junctions` names the `Link` entries the maker creates through its own folder link. `Disk::make_link` makes a junction on Windows and a symbolic link on Unix. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_link_info` reports `reparse_point` equal to `reparse_real` for `link`, `dangling`, `sub-link` and `junction`, and false for `notes.txt`, `sub` and `sub-link/inner.txt`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_info` reports `reparse_point` as false for `notes.txt`, `sub`, `link`, `sub-link` and `junction`, and returns `NotFound` for `dangling`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- The suite asserts that `root` is absolute. (test: `files::files_contract_tests::fake_files_contract`)
- `read_text`: `notes.txt` returns `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_text`: Its link returns the same text. (test: `files::files_contract_tests::fake_files_contract`)
- `read_text`: Invalid UTF-8 gives `NotText`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_text`: A folder gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_text`: A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_text`: A removed temporary file gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_text` (unix): The FIFO `hard/pipe` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_text`, `read_bytes`, `read_info`, `read_link_info`, `resolve_file`, `resolve_dir`, `list`: A file path ending in a separator or `.` (`notes.txt/`, `notes.txt/.`) gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_head`: `notes.txt/` and `notes.txt/.` give `None`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: Inside the supplied root, `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: Outside the supplied root, a path gives `Outside` even with a trailing `/` or `/.` (`notes.txt/` and `notes.txt/.` with `sub` as root). (test: `files::files_contract_tests::fake_files_contract`)
- `read_head`: A limit of 3 returns `hel`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_head`: A limit of 100 returns the whole file, `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_head`: A final link gives `None`; a link in a folder on the way is followed and gives the file's bytes. (test: `files::files_contract_tests::fake_files_contract`)
- `read_head`: A folder gives `None`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_head`: A missing path gives `None`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_head` (unix): The FIFO `hard/pipe` gives `None`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_no_follow`: A direct file returns the bytes of `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: A nested file returns the bytes of `inner\n`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: A link with a trailing separator is not followed: `link/` (a link to a file) gives `NotAFolder`; `sub-link/` (a link to a folder) gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: A final link gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: An intermediate link gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: A file in the middle of the path (`notes.txt/inner.txt`) gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: A folder gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: A file outside the supplied root gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_no_follow`: A parent component in `sub/../notes.txt` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_single_link`: `notes.txt` returns the bytes of `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_single_link`: `hard/one.txt` and `hard/two.txt` both give `HardLinked`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_single_link`: `link`, `sub-link/inner.txt` and `notes.txt/inner.txt` give `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_single_link` (unix): `hard/locked/in.txt` gives `FolderUnreadable` naming `root/hard/locked` with either `root` or `root/hard/locked` as the supplied folder. (test: `files::files_contract_tests::fake_files_contract`)
- `read_single_link` (unix): The FIFO `hard/pipe` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_single_link`: The folder `sub` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_single_link`: `missing.txt` gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_single_link`: With `sub` as root, `notes.txt` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- `list`: The root lists only immediate entries in name order: `bin.dat`, `dangling`, `hard`, `link`, `notes.txt`, `sub`, `sub-link`. (test: `files::files_contract_tests::fake_files_contract`)
- `list`: Regular files have kind `File` and `hard` and `sub` have kind `Folder`. (test: `files::files_contract_tests::fake_files_contract`)
- `list`: All three links have kind `Link`, including `dangling` whose target `gone` is missing. (test: `files::files_contract_tests::fake_files_contract`)
- `list`: `sub` lists only the file `inner.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- `list`: A file gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `list`: A missing folder gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `list`: A removed temporary folder gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `list` (unix): Listing `hard/locked` gives `Other` even though `resolve_dir` succeeds on the folder itself. The contract does not pin the message. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `list` (unix): Listing `hard` gives the FIFO `pipe` kind `Other`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `resolve_dir`: The root resolves to itself. (test: `files::files_contract_tests::fake_files_contract`)
- `resolve_dir`: `sub` and `sub-link` resolve to the same absolute path under the root, `sub`. (test: `files::files_contract_tests::fake_files_contract`)
- `resolve_dir`: A file gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `resolve_dir`: A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_temp_dir`: A stem containing a path separator gives `Outside` and adds nothing. (test: `files::fake_files_create_tests::temp_stems_reject_separators`)
- `make_temp_dir`: Two calls with `contract` create distinct folders. (test: `files::files_contract_tests::fake_files_contract`)
- `make_temp_dir`: Both names start with `cctao-contract-`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_temp_dir`: The first folder lists no entries. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_temp_dir`: `notes.txt/` and `notes.txt/.` give `NotAFolder`; `new/.` gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_temp_dir`: Removing each created folder succeeds. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_temp_dir`: Removing the same folder twice gives `NotFound` on the second call. (test: `files::files_contract_tests::fake_files_contract`)
- `make_temp_file`: A stem containing a path separator gives `Outside` and adds nothing. (test: `files::fake_files_create_tests::temp_stems_reject_separators`)
- `make_temp_file`: Two calls with the same arguments create distinct files. (test: `files::files_contract_tests::fake_files_contract`)
- `make_temp_file`: The first name starts with `cctao-contract-`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_temp_file`: The first name ends in `.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_temp_file`: The first file reads back as `abc`. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_temp_file`: `notes.txt/` and `notes.txt/.` give `NotAFolder` and leave the file intact; `sub/.` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_temp_file`: Removing each created file succeeds. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_temp_file`: Removing the same file twice gives `NotFound` on the second call. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: Writing `abc` to `probe.txt` in a new temporary folder returns `dir/probe.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: The new file reads back as `abc`. (test: `files::files_contract_tests::fake_files_contract`)
- A file made without a mode (`with_file`, or `write_new_file` with `None`) reads back mode `Some(0o644)`. (test: `files::fake_files_write_new_tests::write_new_file_modes`)
- `write_new_file`: With `Some(m)`, `mode` reads back as `Some(m & 0o777)`. (test: `files::fake_files_write_new_tests::write_new_file_modes`)
- `write_new_file`: Removing or replacing an entry drops its mode. (test: `files::fake_files_write_new_tests::write_new_file_modes`)
- `write_new_file`: A hard link shares the file's mode. (test: `files::fake_files_write_new_tests::write_new_file_modes`)
- `write_new_file`: The folder lists only `probe.txt` with kind `File`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: Writing `probe.txt` again gives `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: The failed write leaves `abc` intact. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: An empty name gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: The name `.` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: The name `..` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: The name `../x` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: The name `a/b` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: An absolute name gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: A folder given as `notes.txt/` gives `NotAFolder`; a folder given as `new/.` gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: Writing `x.txt` through `sub/.` makes `x` readable at both the returned path and `sub/x.txt`; the suite then removes `sub/x.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: A missing folder gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: Using `notes.txt` as the folder gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: Removing the temporary folder containing the file succeeds. (test: `files::files_contract_tests::fake_files_contract`)
- `write_new_file`: Reading the file after folder removal gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_bytes`: `notes.txt` returns the bytes of `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_bytes`: A link to `notes.txt` returns the same bytes. (test: `files::files_contract_tests::fake_files_contract`)
- `read_bytes`: `bin.dat` returns `[0xff, 0xfe, 0x00]` without UTF-8 decoding. (test: `files::files_contract_tests::fake_files_contract`)
- `read_bytes`: A folder gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_bytes`: A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_bytes` (unix): The FIFO `hard/pipe` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_info`: `notes.txt` and its link both give kind `File` and length 6. (test: `files::files_contract_tests::fake_files_contract`)
- `read_info`: `sub` and its link both give kind `Folder` and length 0. (test: `files::files_contract_tests::fake_files_contract`)
- `read_info`: `sub/` and `sub/.` give kind `Folder`. (test: `files::files_contract_tests::fake_files_contract`)
- `resolve_dir`: `sub/` and `sub/.` resolve to `sub` under the canonical root. (test: `files::files_contract_tests::fake_files_contract`)
- `read_info`: A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_link_info`: `notes.txt` gives kind `File` and length 6. (test: `files::files_contract_tests::fake_files_contract`)
- `read_link_info`: `sub` gives kind `Folder` and length 0. (test: `files::files_contract_tests::fake_files_contract`)
- `read_link_info`: A final symbolic link or a folder link made by `make_link` gives `Link` and length 0. (test: `files::files_contract_tests::fake_files_contract`)
- `read_link_info`: For a file target, `make_link` gives `File` with the target’s byte length on Windows and `Link` with length 0 on unix. (test: `files::files_contract_tests::fake_files_contract`)
- `read_link_info`: The trailing separator in `sub-link/` follows the link and gives kind `Folder`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_link_info`: An intermediate link is followed: `sub-link/inner.txt` gives kind `File` and length 6. (test: `files::files_contract_tests::fake_files_contract`)
- `read_link_info`: A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `read_info`, `read_link_info` (unix): The FIFO `hard/pipe` gives kind `Other` and length 0. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_info` (unix): The FIFO `hard/pipe` gives mode `Some(0o600)`; the host maker sets that mode after `mkfifo` so the umask cannot change it. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `resolve_file`: `notes.txt` and its link both resolve to the canonical path of `notes.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- `resolve_file`: `sub-link/inner.txt` resolves to `sub/inner.txt` under the canonical root. (test: `files::files_contract_tests::fake_files_contract`)
- `resolve_file`: A folder gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- `resolve_file`: A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `resolve_file` (unix): The FIFO `hard/pipe` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `make_dir`: `new/` creates the folder. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir`: A new name ending in a `.` component (`new/.`, `new/./`) gives `NotFound` and creates nothing, on every OS. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir`: `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir`: `sub/`, `sub/.` and `sub-link/` give `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir`: A new folder is empty. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir`: An existing folder gives `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir`: A link to a folder gives `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir`: A missing parent gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir`: A file as the parent gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir_all`: `notes.txt/` and `notes.txt/.` give `NotAFolder`; `sub/` and `sub/.` give `Ok(())`; `new/.` gives `NotFound` and creates nothing. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir_all`: `notes.txt/sub/.` gives `NotAFolder` and creates nothing; `notes.txt` remains a six-byte `File`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir_all`: Creating `a/b/c` also creates the missing parents. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir_all`: An existing folder gives `Ok(())`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir_all`: A link to a folder gives `Ok(())`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir_all`: A file at the requested path gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_dir_all`: A file as the parent gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: A link to the absolute path of `notes.txt` reads back as `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: Listing a link to the absolute path of `sub` gives only `inner.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: A new destination `new/` gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: A target given as `notes.txt/` or `notes.txt/.` (a file marked as a folder) gives `NotAFolder` and makes no link. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: A new destination ending in a `.` component (`new/.`, `new/./`) gives `NotFound` and creates nothing, on every OS. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: Destinations `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: Destinations `sub/`, `sub/.` and `sub-link/` give `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: A relative target gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: A missing absolute target gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: Neither invalid target leaves a link behind. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: Reusing the folder link’s name gives `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- `make_link`: A missing parent of the link gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: Copying `notes.txt` leaves both source and copy with the bytes of `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: A link at `from` is followed and the copy contains the target’s bytes. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: An existing file at `to` gives `Exists` and keeps its bytes. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: A new destination `new/` gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: A source given as `notes.txt/` or `notes.txt/.` (a file marked as a folder) gives `NotAFolder` and makes nothing. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: A new destination ending in a `.` component (`new/.`, `new/./`) gives `NotFound` and creates nothing, on every OS. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: Destinations `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: Destinations `sub/`, `sub/.` and `sub-link/` give `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: A folder at `from` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: A missing source gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file`: A missing destination parent gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- `copy_file` (unix): The FIFO `hard/pipe` as the source gives `NotAFile` and makes no copy. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `remove_entry`: Removing a file link leaves the target’s bytes intact. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_entry`: Removing a folder link leaves the target and its contents intact. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_entry`: Removing a file leaves no entry at its path. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_entry`: Removing an empty folder leaves no entry at its path. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_entry`: A nonempty folder gives `Other` and retains its file. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_entry`: `notes.txt/` and `notes.txt/.` give `NotAFolder` and leave the file intact. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_entry`: A folder link with a trailing separator (`sub-link/`, `empty-link/`) gives `NotAFolder` and leaves the link and target intact. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_entry`: `new/` and `empty/.` give `Ok(())` and remove the empty folder. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_entry`: Nonempty `sub/` gives `Other` and retains `inner.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- `remove_entry`: A missing entry gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)

## files_contract_locked

- On unix both makers refuse access under `hard/locked`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

- `read_bytes`, `read_info`, `read_link_info`, `resolve_file`, `make_dir`, `make_dir_all`, `make_link` (link location), `copy_file` (source or destination), `remove_entry` and `remove_temp_file`: A path under `hard/locked` gives `Other` whether it exists or not. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_text`: Both `hard/locked/in.txt` and `hard/locked/missing.txt` give `Other`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `list`: `hard/locked/deep` gives `Other`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `resolve_dir`: `hard/locked` itself resolves, but a path under it gives `Other`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `write_new_file`, `remove_temp_dir`: `hard/locked` or a path under it gives `Other`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- Nothing is written or removed. The fake tree is unchanged; on disk `hard/locked` still contains only `deep` and `in.txt` with `in\n`. (test: `files::fake_files_with_unreadable_folder_tests::locked_refusals_change_nothing`, `files_contract::disk_obeys_contract`)
- After the refusals, `list(hard)` is unchanged and `hard/locked` still resolves after `remove_temp_dir` fails. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_head`: `hard/locked/in.txt` gives `None`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_no_follow`: `hard/locked/in.txt` gives `FolderUnreadable` naming `root/hard/locked`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## files_contract_read

- Checks byte reads, file resolution and the kinds and lengths of links and their targets on both makers. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## files_contract_make

- Checks copying without overwriting and creating a folder or its missing parents on both makers. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## files_contract_links

- Checks link creation, listing through a folder link and removal without changing targets on both makers. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## files_contract_identity

- Checks on unix, identity across reads, hard links, rename and append, and distinct identities for a link and its target on both makers. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## files_contract_still_linked

- Runs before `files_contract_single_link` reuses `hard/two.txt`. Both makers read `notes.txt` with one link and `hard/one.txt` and `hard/two.txt` with two. Links and other walk failures give the same errors as `read_single_link`. (tests: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## files_contract_single_link

- Checks one live name, hard links, reuse of a removed name and refusals on the no-follow walk on both makers. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## files_contract_trailing

- Checks folder markers on existing files, folders, links and missing names, including failed creates on both makers. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## files_contract_rename_append

- Checks rename, replacement, append to new and existing files and refusal of live and dangling links on both makers. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## files_contract_modes (unix)

- `Some(0o777)` reads back exactly. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `Some(0o640)` reads back exactly. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_info` through the link reports the target mode `Some(0o640)`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `read_link_info` reports the link’s own mode, present and different from the target’s. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- Rename keeps `Some(0o640)`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- Append keeps `Some(0o640)`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## FakeFiles::with_failing_call

- Each of the 23 `FilesOp` values, including `ReadStillLinked`, fails the first outermost call of its own method (`None` for `read_head`). (test: `files::fake_files_with_failing_call_tests::each_op_fails_its_own_method`)
- with_failing_call(op, n, error): the nth outermost call of op returns error and does nothing else; internal calls not counted. ZUT names the engines File reach (MakeTempFile, n=1) and Dir reach (MakeTempDir, then WriteNewFile). (test: `files::fake_files_with_failing_call_tests::failing_call_counts_outermost_calls_and_leaves_no_effect`)

## FakeFiles::with_short_write

- For `WriteNewFile`, `MakeTempFile` and `CopyFile`, the nth call leaves no entry. `k` appears only in the error text `Other("short write after k bytes")`. (test: `files::fake_files_with_short_write_tests::short_write_on_write_new_file_make_temp_file_copy_file_not_append`)
- The other 20 operations, including `Append` and `ReadStillLinked`, panic when the fake is built. (test: `files::fake_files_with_short_write_tests::short_write_panics_for_every_other_op`)

## FakeFiles::with_change_after

- `with_change_after`: The nth call inserts or replaces the path (creating missing parents and assigning a new identity) or removes it and everything under it. `Append` applies the change between the look and the append. `ReadStillLinked` applies it between link counts. Other operations apply it at the end of the call. (tests: `files::fake_files_with_change_after_tests::change_after_replaces_removes_or_inserts_entries`, `files::fake_files_append_tests::append_checks_the_entry_after_the_look`)

## FakeFiles::write_new_mode

- After `write_new_file` with `None`, `write_new_mode(path)` gives `Some(None)`. (test: `files::fake_files_write_new_mode_tests::write_new_mode_records_the_mode_as_passed`)
- After `write_new_file` with `Some(m)`, it gives `Some(Some(m))` with `m` as passed, unmasked; `read_info` still reports `m & 0o777`. (tests: `files::fake_files_write_new_mode_tests::write_new_mode_records_the_mode_as_passed`, `files::fake_files_write_new_tests::write_new_file_modes`)
- A path `write_new_file` never wrote, including one made by `with_file`, gives `None`. (test: `files::fake_files_write_new_mode_tests::write_new_mode_records_the_mode_as_passed`)
- Removing the file does not clear its record. (test: `files::fake_files_write_new_mode_tests::write_new_mode_records_the_mode_as_passed`)

## FakeFiles::identity

- The fake reports `Some((0, n))` on every platform, with distinct counters for distinct files and the same counter for hard links. (test: `files::fake_files_identity_of_tests::fake_identity_is_zero_and_a_counter`)
- On unix identity is present, equal for repeated reads and hard links, different for distinct files and preserved by rename and append. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- Replacing a file gives it a new identity. (test: `files::fake_files_with_change_after_tests::change_after_replaces_removes_or_inserts_entries`)
- A file replacing a FIFO can be appended to and renamed without inheriting its FIFO marker. (test: `files::fake_files_forget_entry_tests::a_file_replacing_a_fifo_can_be_appended_and_renamed`)

## FakeFiles::new

- Starts the file fixture. (test: `files::files_contract_tests::fake_files_contract`)

## FakeFiles::with_file

- Supplies text and binary files. (test: `files::files_contract_tests::fake_files_contract`)

## FakeFiles::with_folder

- Adds a subfolder. (test: `files::files_contract_tests::fake_files_contract`)

## FakeFiles::with_link

- Adds links to a file and a folder. (test: `files::files_contract_tests::fake_files_contract`)

## FakeFiles::with_hard_link

- Adds a second name for the same node from `FilesScenario::hard_links`. (test: `files::files_contract_tests::fake_files_contract`)
- Removing a name leaves the other names `HardLinked` only while two or more share the node. (test: `files::files_contract_tests::fake_files_contract`)
- Writing an entry again at the same path breaks its tie to the old hard-link node. (test: `files::fake_files_insert_tests::replacing_a_hard_link_retires_its_identity`)

## FakeFiles::with_unreadable_folder

- Marks a folder from `FilesScenario::unreadable_folders` as unreadable. See [files_contract_locked](#files_contract_locked) for paths under that folder. (test: `files::files_contract_tests::fake_files_contract`)

## FakeFiles::with_fifo

- Adds a FIFO from `FilesScenario::fifos`, with mode `0o600`. (test: `files::files_contract_tests::fake_files_contract`)

## FakeFiles::read_single_link

The fake counts live names sharing a node. It has no open handle. To model the last link disappearing, `read_still_linked` applies a scripted change during the call.

- A FIFO gives `NotAFile`, an unreadable ancestor gives `FolderUnreadable` naming it and a middle non-folder gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)

## FakeFiles::read_still_linked

- Reads without following links. A path missing at the outset gives `NotFound`. Removing or replacing the opened file's last name during the call gives `Changed`. If another hard link survives, the read returns the opened file's bytes. (tests: `files::files_contract_tests::fake_files_contract`, `files::fake_files_read_still_linked_tests::read_still_linked_checks_changes_and_accepts_hard_links`)

## FakeFiles::make_link

- A link made to the absolute path of `sub` has kind `Link` and lists the target’s `inner.txt`. (test: `files::files_contract_tests::fake_files_contract`)

## FakeFiles::walk

- An absolute nested file is reachable without following links. (test: `files::files_contract_tests::fake_files_contract`)
- With following enabled a link reaches its target. (test: `files::files_contract_tests::fake_files_contract`)
- With following disabled a link gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing path gives `NotFound` unless an unreadable ancestor gives `Other` first. See [files_contract_locked](#files_contract_locked). (test: `files::files_contract_tests::fake_files_contract`)

## FakeFiles::resolve

- Ordinary components lead to the nested file. (test: `files::files_contract_tests::fake_files_contract`)
- A relative file link resolves beside the link. (test: `files::files_contract_tests::fake_files_contract`)
- A folder link resolves to its absolute target. (test: `files::files_contract_tests::fake_files_contract`)
- A final link without following gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- An intermediate link without following gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- An absent entry gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- A parent component steps back one folder. (test: `files::fake_files_resolve_tests::resolve_cases`)
- A path through a regular file gives `NotAFolder`. (test: `files::fake_files_resolve_tests::resolve_cases`)
- A link cycle gives `Link` once the 40-link budget runs out. (test: `files::fake_files_resolve_tests::resolve_cases`)

## FakeFiles::rename

- Source missing: NotFound. (test: `files::files_contract_tests::fake_files_contract`)
- Source is a folder: NotAFile. (test: `files::files_contract_tests::fake_files_contract`)
- Source marked, names a file: NotAFolder. (test: `files::files_contract_tests::fake_files_contract`)
- Destination is a folder: NotAFile (a link to a folder too). (test: `files::files_contract_tests::fake_files_contract`)
- Marked, names a file: NotAFolder. (test: `files::files_contract_tests::fake_files_contract`)
- Marked, names a folder: Exists. (test: `files::files_contract_tests::fake_files_contract`)
- Marked, missing: NotFound. (test: `files::files_contract_tests::fake_files_contract`)
- Parent folder missing: NotFound. (test: `files::files_contract_tests::fake_files_contract`)
- Parent is a file: NotAFolder. (test: `files::files_contract_tests::fake_files_contract`)
- Existing file: replaced, Ok. (test: `files::files_contract_tests::fake_files_contract`)

## FakeFiles::append

- In a fresh folder, `notes.txt` starts as `NotFound`. The first append creates it with `one`; the next produces `onetwo`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- Path is a folder: NotAFile. (test: `files::files_contract_tests::fake_files_contract`)
- Appending to `link` or `dangling` gives `Link`. `dangling` remains a link and `gone` remains missing. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- Path is a FIFO: NotAFile. (test: `files::files_contract_tests::fake_files_contract`)
- Marked, names a file: NotAFolder. (test: `files::files_contract_tests::fake_files_contract`)
- Marked, names a folder: Exists. (test: `files::files_contract_tests::fake_files_contract`)
- Marked, missing: NotFound. (test: `files::files_contract_tests::fake_files_contract`)
- Parent folder missing: NotFound. (test: `files::files_contract_tests::fake_files_contract`)
- Parent is a file: NotAFolder. (test: `files::files_contract_tests::fake_files_contract`)
- Existing file: bytes added, Ok. (test: `files::files_contract_tests::fake_files_contract`)
- A change scripted on Append lands between the look and the append. The fake gives Disk's Unix answers: replacing a file with another file gives Changed, a link gives Link, a folder gives NotAFile, and removal gives NotFound. If the path was absent, any entry appearing (a file, a link or a folder) gives Exists. No bytes are appended on refusal. A FIFO cannot be scripted with ScenarioEntry. (test: `files::fake_files_append_tests::append_checks_the_entry_after_the_look`; Disk's case: `integration::append_file_tests::append_file_refuses_a_swap_after_the_look`, `opened_append_refusal_tests::opened_append_refusal_cases`)

## FakeFiles::append_to_links

- An append through one hard-link name reaches every name of that file. (test: `files::fake_files_append_to_links_tests::append_through_a_hard_link_updates_both_names`)

## FakeFiles::insert

- Missing ancestor folders become accessible. (test: `files::files_contract_tests::fake_files_contract`)
- Replacing an entry at the same path leaves the new entry independent of the old hard-link node. (test: `files::fake_files_insert_tests::replacing_a_hard_link_retires_its_identity`)
- A file retains its bytes. (test: `files::files_contract_tests::fake_files_contract`)
- A folder holds its nested entry. (test: `files::files_contract_tests::fake_files_contract`)
- A link retains its own kind and target. (test: `files::files_contract_tests::fake_files_contract`)
- A second entry at the same path replaces the first. (test: `files::fake_files_insert_tests::a_second_entry_at_a_path_replaces_the_first`)

### FakeFiles helpers

#### FakeFiles::make

- Carries the conditions of `make_dir`, `make_link`, `copy_file`: create only at a free name in a resolved parent. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::make_parents

- Carries the conditions of `make_dir_all`: create missing parents, accept existing folders and reject file ancestors. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::entry_path

- Carries the conditions of `make_dir`, `remove_entry`, `read_link_info`: resolve the parent without following the final entry and refuse unreadable ancestors. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::file_path

- Carries the conditions of `resolve_file`: follow links to files, reject folders and FIFOs and report missing paths. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::bytes_at

- Carries the conditions of `read_bytes`: return the stored bytes or reject a folder or a FIFO. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::identity_of

- Carries the conditions of `read_info`: assign distinct file counters and share one across hard links. (test: `files::fake_files_identity_of_tests::fake_identity_is_zero_and_a_counter`)

#### FakeFiles::unreadable_above

- Carries the conditions of `read_head`, `read_no_follow`: return `None` or name the unreadable ancestor in `FolderUnreadable`. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::folder_unreadable

- Carries the conditions of `list`, `write_new_file`, `remove_temp_dir`: refuse the locked folder itself. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::permission_denied

- Carries the conditions of `list`, `write_new_file`, `remove_temp_dir`: report permission refusals as `Other`. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::refuse_marked_new

- Carries the conditions of `copy_file`, `make_link`, `rename`, `append`: reject marked file, folder and missing destinations with `NotAFolder`, `Exists` and `NotFound` respectively. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::remove_one

- Carries the conditions of `remove_entry`: remove files, links and empty folders, preserve link targets and refuse nonempty folders. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::remove_temp_dir_in

- Carries the conditions of `remove_temp_dir`: remove the subtree, report repeat removal and refuse locked folders. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::remove_temp_file_in

- Carries the conditions of `remove_temp_file`: remove a file once and reject missing, marked or inaccessible paths. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::rename_in

- Carries the conditions of `rename`: move or replace files, preserve identity on unix and keep the source intact on refusal. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::read_head_in

- Carries the conditions of `read_head`: limit the byte prefix and return `None` for final links, folders, FIFOs, marked or inaccessible paths. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::read_no_follow_in

- Carries the conditions of `read_no_follow`: read plain descendants and refuse outside paths, links, middle files and unreadable ancestors. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::read_single_link_in

- Carries the conditions of `read_single_link`: reject multiple live names and FIFOs and read independent files after name reuse. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::read_still_linked_in

- Shares the walk and FIFO refusal in `link_check_path` with `read_single_link_in`. The successful read establishes at least one name. The fake records the opened file's identity before applying the scheduled change once during the call. The second count includes only live file names sharing that identity; zero gives `Changed`. (test: `files::fake_files_read_still_linked_tests::read_still_linked_checks_changes_and_accepts_hard_links`)

#### FakeFiles::info

- Carries the conditions of `read_info`, `read_link_info`: report kind, length, identity and mode for the target or the entry itself. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::append_in

- Carries the conditions of `append`: create missing files, extend existing files and reject links, folders, FIFOs and marked names. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::make_dir_in

- Carries the conditions of `make_dir`: create an empty folder, distinguish trailing separators from `/.` and reject occupied names. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::insert_new

- Carries the conditions of `make`, `write_new_file`: insert at a free name and return `Exists` without overwriting. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::copy

- Carries the conditions of `copy_file`: follow source links, copy bytes to a fresh name and reject invalid sources or destinations. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::list_in

- Carries the conditions of `list`: list immediate children in name order with their own kinds (a FIFO is `Other`) and reject inaccessible folders. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::link

- Carries the conditions of `make_link`: require an absolute existing target and create the platform’s file or folder link without overwriting. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::forget_entry

- Carries the conditions of `remove_entry`, `remove_temp_dir`, `rename`: clear FIFO state so a replacement file accepts append and rename. (test: `files::fake_files_forget_entry_tests::a_file_replacing_a_fifo_can_be_appended_and_renamed`)

#### FakeFiles::write_new_in

- Carries the conditions of `write_new_file`: require a plain name in an accessible folder, preserve existing bytes on collision and store the requested mode. (test: `files::files_contract_tests::fake_files_contract`)

#### FakeFiles::run

- Carries `with_failing_call`: count only outermost calls and inject the selected failure without side effects. (test: `files::fake_files_with_failing_call_tests::failing_call_counts_outermost_calls_and_leaves_no_effect`, `files::fake_files_with_failing_call_tests::each_op_fails_its_own_method`)
- Carries `with_short_write`: return the short-write error without creating an entry. (test: `files::fake_files_with_short_write_tests::short_write_on_write_new_file_make_temp_file_copy_file_not_append`)
- Carries `with_change_after`: replace, remove or insert entries on the selected call. (test: `files::fake_files_with_change_after_tests::change_after_replaces_removes_or_inserts_entries`)

## create

- A directory starts empty. (test: `files::files_contract_tests::fake_files_contract`)
- Repeated directory requests give distinct paths. (test: `files::files_contract_tests::fake_files_contract`)
- A temporary file retains its supplied bytes. (test: `files::files_contract_tests::fake_files_contract`)
- Repeated file requests give distinct paths. (test: `files::files_contract_tests::fake_files_contract`)
- The file name carries the requested stem and extension. (test: `files::files_contract_tests::fake_files_contract`)
- A name already taken in the temporary folder is skipped for the next. (test: `files::fake_files_create_tests::a_taken_temp_name_is_skipped`)

## files_contract_write

- Checks the returned path of a new file. (test: `files::files_contract_tests::fake_files_contract`)
- Checks the stored bytes. (test: `files::files_contract_tests::fake_files_contract`)
- Checks the file appears in the listing. (test: `files::files_contract_tests::fake_files_contract`)
- Checks duplicate creation gives `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- Checks a duplicate leaves the original bytes intact. (test: `files::files_contract_tests::fake_files_contract`)
- Checks an empty name gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- Checks `.` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- Checks `..` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- Checks `../x` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- Checks `a/b` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- Checks an absolute name gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- Checks a missing directory gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- Checks a file as parent gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- Checks removal of the containing directory succeeds. (test: `files::files_contract_tests::fake_files_contract`)
- Checks the removed file gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)

## repo_contract

- init(repo) Ok, top and HEAD unchanged; init(missing) NotAWorkingCopy, top(missing) NotAWorkingCopy, missing absent after; init(afile) NotAWorkingCopy; top(plain) NotAWorkingCopy before, after init(plain) top(plain) is plain; top(repo/sub) is repo before, after init(repo/sub) top is repo/sub. (test: `repo::repo_contract_tests::fake_repo_contract`, `git_repo_contract`)
- The suite asserts that `place` is absolute. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `top`: The original working copy returns its own root. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `top`: The enclosing folder gives `NotAWorkingCopy`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `top`: A folder that does not exist gives `NotAWorkingCopy`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `top`: The new copy returns its own root. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `resolve_revision`: `base` and `HEAD` resolve to distinct IDs. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `resolve_revision`: An unknown branch gives `None`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `commits_between`: From base to tip, only the tip is returned. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `commits_between`: From tip to itself, the list is empty. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `commit_details`: The tip's only parent is the base. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `commit_details`: The tip's author is the scenario person. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `commit_details`: The tip's committer is the scenario person. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `commit_details`: The tip message is `tip\n`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `commit_details`: The base has no parents. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `commit_details`: The base message is `base\n`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `commit_signature`: The tip is `Unsigned` with neither signer nor key. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The fake lowercases a full hex ID before it looks up a commit. `commit_details`, `commit_signature`, `commits_between` and `file_bytes_at_revision` return the same results for the full tip ID in upper- and lower-case hex. (test: `repo::repo_contract_tests::fake_repo_contract`, `repo_contract::git_repo_contract`)
- `file_bytes_at_revision`: At base, `a.txt` contains `one\n`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `file_bytes_at_revision` and `read_no_follow_at_revision`: With the full tip id in lower- or upper-case hex, `a.txt` contains `one\ntwo\n`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `file_bytes_at_revision`: At base, `b.txt` gives `None`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `file_bytes_at_revision`: An unknown full id gives `None`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `read_no_follow_at_revision`: The kinds commit holds a file, an executable file, `-run`, `dir/inner.txt`, a link and a nested repository. Read from the top and from a subfolder, the files give their bytes; the link, a path under it, the folder, the nested repository and a missing path give `None`. (test: `repo::repo_contract_tests::fake_repo_contract`, through `repo_contract_read_no_follow::check_read_no_follow`)
- `read_no_follow_at_revision`: A folder that is not a working copy and a bad revision give `file_bytes_at_revision`'s error on `f.txt` and `-run`; the bad revision's error is `Failed`. For an unknown full id, both methods give `None`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `changes`: Against the base revision, only `a.txt` (changed) and `b.txt` (added) appear. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `changes`: Against `LastRevision`, only `a.txt` (changed) and `b.txt` (added) appear. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `changes`: Both comparisons include a patch. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `added_lines`: From base, filtering to `a.txt` returns `2..4`, including uncommitted line 3 (`three`) in the working copy. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `added_lines`: From the tip, an empty filter returns only `a.txt` with `3..4`, the working copy’s uncommitted line `three`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `tracked_entries`: The original paths are `.gitignore`, `a.txt`, `b.txt` and `keep.txt`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `tracked_entries`: Each original entry has kind `File`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `tracked_entries`: Each original entry has state `CheckedOut`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `tracked_entries`: The base copy contains only `.gitignore`, `a.txt` and `keep.txt`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `untracked_entries`: The result lists the scenario's untracked paths (`u.txt` in this fixture). (test: `repo::repo_contract_tests::fake_repo_contract`)
- `ignored_folders`: The result lists each ignored file's top folder with a trailing `/`, deduplicated in first-seen order (`build/` in this fixture). (test: `repo::repo_contract_tests::fake_repo_contract`)
- `nested_repository_pins`: Without nested repositories the list is empty. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `make_working_copy_at`: Creating a copy at the base revision succeeds. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `make_working_copy_at`: Reusing its destination gives `Failed`. (test: `repo::repo_contract_tests::fake_repo_contract`)

## RepoScenario::untracked_paths

- The scenario preserves input order: `z.txt`, then `a.txt`. (test: `repo::repo_contract_tests::fake_repo_contract`)

## RepoScenario::ignored_folders

- `out/tmp/x.o`, `build/x.o` and `out/y.o` yield `out/`, then `build/`, without repeating `out/`. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::new

- Starts the repository fixture. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::with_commit

- Supplies the base and tip histories and files. (test: `repo::repo_contract_tests::fake_repo_contract`)
- Records each file as a `File` entry. (test: `repo::repo_contract_tests::fake_repo_contract`, the `tracked_entries` kind row)

## FakeRepo::with_entries

- Records each entry's kind with its bytes. (test: `repo::fake_repo_with_entries_tests::with_entries`)
- `read_no_follow_at_revision` gives a `File`'s or `ExecutableFile`'s bytes by its path from the top, from any folder under the copy; any other kind, a folder and a missing path give `None`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `file_bytes_at_revision` still gives any recorded entry's bytes, a link's target included. (test: `repo::fake_repo_with_entries_tests::with_entries`)
- `make_working_copy_at` carries each entry's recorded kind into `tracked_entries`. (test: `repo::fake_repo_with_entries_tests::with_entries`)
- `RepoCall::ReadNoFollowAtRevision` injects a failure into `read_no_follow_at_revision`. (test: `repo::fake_repo_with_entries_tests::with_entries`)
- An id that is not 40 or 64 hex digits is looked up as a commit name; an unknown one, such as `abc` or 65 hex digits, gives `Failed` (`unknown commit`, exit 128) from `read_no_follow_at_revision` and `file_bytes_at_revision`. (test: `repo::fake_repo_repo_tests::repository_errors`; the bad revision row of `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::with_name

- Binds `base` to its commit. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::with_folder and FakeRepo::with_file

- with_folder(path) and with_file(path) record which folders and files exist. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::with_copy

- Sets the working copy's tip and entries. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::with_changes

- Supplies paths and a patch for each comparison. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::with_added_lines

- Supplies line ranges for each revision. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::with_failure

- with_failure(RepoCall::Init, error) makes init alone answer error; row in fake_repo_with_failure_tests. (test: `repo::fake_repo_with_failure_tests::with_failure`)
- Each `RepoCall` fails only its own method; every other method on the same fake answers. (test: `repo::fake_repo_with_failure_tests::with_failure`)
- Setting `RepoError::Stopped` for `changes` returns that error with its message `stopped` intact. (test: `repo::fake_repo_with_failure_tests::with_failure`)
- With two failures set for one call, the later one is returned. (test: `repo::fake_repo_with_failure_tests::with_failure`)

## FakeRepo::injected

- With no failure set, every method answers successfully. (test: `repo::fake_repo_with_failure_tests::with_failure`)
- A matching call returns its injected error. (test: `repo::fake_repo_with_failure_tests::with_failure`)
- Every call is counted under its `RepoCall` before the failure lookup, so a call that answers its injected error still counts. (test: `repo::fake_repo_calls_tests::calls`)

## FakeRepo::calls

- A `RepoCall` never called reads 0. (test: `repo::fake_repo_calls_tests::calls`)
- One call of each of the 15 Repo methods reads 1 for its own `RepoCall` and leaves every other at 0. (test: `repo::fake_repo_calls_tests::calls`)
- Two calls of one method read 2. (test: `repo::fake_repo_calls_tests::calls`)

## FakeRepo::top_of

- `top_of` finds the working copy root from a descendant folder. (test: `repo::repo_contract_tests::fake_repo_contract`)
- A folder outside every working copy gives `NotAWorkingCopy`. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::init

- init answers Ok(()) for a working-copy top already set with with_copy, or one it made earlier. (test: `repo::repo_contract_tests::fake_repo_contract`, `repo::fake_repo_repo_tests::repository_errors`)
- For a path recorded with with_folder (and not with_file), init makes an unborn repository there and answers Ok(()). Any other path answers NotAWorkingCopy. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::top

- top returns the nearest working copy or unborn repository at or above the folder. (test: `repo::repo_contract_tests::fake_repo_contract`)
- `top` finds the working copy root from a descendant folder. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::commits_between

- `commits_between` excludes the base and its ancestors and lists the remaining commits oldest first, ending with the merge. (test: `repo::fake_repo_repo_tests::history_and_checkout`)

## FakeRepo::with_signature

- The signed side commit reads `Good` with signer `A` and no key. (test: `repo::fake_repo_repo_tests::history_and_checkout`)
- The root stays `Unsigned` with no signer or key. (test: `repo::fake_repo_repo_tests::history_and_checkout`)

## FakeRepo::make_working_copy_at

- `make_working_copy_at` sets `HEAD` to the requested commit, with no untracked entries or ignored folders. (test: `repo::fake_repo_repo_tests::history_and_checkout`)

## FakeRepo::tracked_entries

- `tracked_entries` lists the new copy's checked-out files in name order. (test: `repo::fake_repo_repo_tests::history_and_checkout`)

## FakeRepo::commits_between, FakeRepo::commit_details, FakeRepo::commit_signature, FakeRepo::file_bytes_at_revision, FakeRepo::read_no_follow_at_revision, FakeRepo::changes, FakeRepo::added_lines, FakeRepo::make_working_copy_at

- An unknown commit in a working copy gives `Failed` with message `unknown commit` and exit status 128. For `file_bytes_at_revision` and `read_no_follow_at_revision`, this applies only when the unknown id is not a full id. (tests: `repo::fake_repo_repo_tests::repository_errors`, `repo::repo_contract_tests::fake_repo_contract`)
- Folders outside every working copy give `NotAWorkingCopy`, even for an unknown commit. (test: `repo::fake_repo_repo_tests::repository_errors`)

## FakeRepo::resolve_revision, FakeRepo::tracked_entries, FakeRepo::untracked_entries, FakeRepo::ignored_folders, FakeRepo::nested_repository_pins

- A sibling folder named `repo2` gives `NotAWorkingCopy`. (test: `repo::fake_repo_repo_tests::repository_errors`)

## FakeRepo::copy

- On an unborn repository made by `init`, `resolve_revision`, `tracked_entries`, `untracked_entries`, `ignored_folders` and `nested_repository_pins` answer `Failed` with message `unborn repository` and exit status 128. (test: `repo::fake_repo_repo_tests::repository_errors`)
- The original working copy supplies its tracked entries. (test: `repo::repo_contract_tests::fake_repo_contract`)
- A checkout supplies its own tracked entries. (test: `repo::repo_contract_tests::fake_repo_contract`)
- A sibling outside the working copy gives `NotAWorkingCopy`. (test: `repo::fake_repo_repo_tests::repository_errors`)

## FakeRepo::copy_mut

- The registered copy receives changes for each comparison. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The registered copy keeps separate added lines for each revision. (test: `repo::repo_contract_tests::fake_repo_contract`)

## FakeRepo::history

- Walking from the tip excludes the already visited base. (test: `repo::repo_contract_tests::fake_repo_contract`)
- Equal endpoints yield no commits. (test: `repo::repo_contract_tests::fake_repo_contract`)
- A merge excludes shared ancestry and lists the remaining parent before the merge. (test: `repo::fake_repo_repo_tests::history_and_checkout`)
- A missing starting commit gives `Failed`. (test: `repo::fake_repo_repo_tests::repository_errors`)

## full_hex

- Only an id of 40 or 64 hex digits is full, and it is lower-cased; any other id is not. (test: `repo::fake_repo_full_hex_tests::full_hex_cases`)

## FakeRepo::commit

- A known ID selects the corresponding commit details. (test: `repo::repo_contract_tests::fake_repo_contract`)
- Different commits supply different bytes for the same path. (test: `repo::repo_contract_tests::fake_repo_contract`)
- An unknown ID gives `Failed` with `unknown commit` and status 128. (test: `repo::fake_repo_repo_tests::repository_errors`)
