# ports: conditions

Where a line names a trait’s contract test, it says where the suite ran: `processes_contract::procio_obeys_processes_contract` runs it on procio, a `files_contract::` test such as `files_contract::disk_obeys_contract` runs it on the host’s disk, and the other contract tests run it on the fake in `ports-fakes`. Each real implementation runs the same suite in its own tests.

## Processes::run

- Running `echo-back` by name echoes `hello\n` from stdin to stdout. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- Stderr is empty for `echo-back`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A program that does not end within `cmd.timeout` gives `TimedOut` naming the program, with `after` equal to the timeout. (tests: `processes::processes_contract_tests::fake_processes_obey_contract`, `processes_contract::procio_obeys_processes_contract`)
- On unix a child killed by a signal gives `Ok` with `code: None`. (tests: `processes::processes_contract_tests::fake_processes_obey_contract`, `processes_contract::procio_obeys_processes_contract`)
- Stderr is captured in full: a program copying stdin to stderr returns those bytes on stderr with empty stdout. (tests: `processes::processes_contract_tests::fake_processes_obey_contract`, `processes_contract::procio_obeys_processes_contract`)
- Exit code 3 is returned as output, not an error. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A missing program gives `NotFound` naming that program. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A full path works without PATH and returns code 3. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- With empty stdin the full-path invocation returns empty stdout. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- An existing non-executable file or folder run by path gives `Spawn` naming that path, with `PermissionDenied` on unix. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `run` (Windows): A full path without the `.exe` extension gives `NotFound` naming that path when only the `.exe` file exists; Windows never adds suffixes to explicit paths. (test: `processes::processes_contract_tests::fake_processes_obey_contract`, `processes_contract::procio_obeys_processes_contract`)
- A relative program with a separator runs from the child’s `cwd` (`./x`, `dir/x`). (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A missing relative path gives `NotFound` naming the original program. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- `../<dir>/x` from the child’s `cwd` and an absolute `<folder>/../<dir>/x` both run the program. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A program below a plain file (`plain.txt/x`) gives `NotFound` naming the program. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- On unix a program below an unreadable folder gives `Spawn` naming the program with `PermissionDenied`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- On Windows PATHEXT `.cmd` runs a program stored as `.CMD`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)

## Processes::which

- The executable's parent is the absolute PATH folder. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- Its file stem is `echo-back`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A missing program gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- The bare name `plain.txt` gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A plain file by full path gives `None` on unix and the path on Windows. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- On Windows PATHEXT `.cmd` finds the `.CMD` program and returns the `.cmd` spelling. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- An empty name gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- Absent PATH gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A relative PATH entry gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)

## Processes::which_in_dir

- The absolute folder yields the same executable path as `which`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A relative folder gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A missing folder gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- An empty name gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A name containing `/` gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)
- A non-executable file gives `None`. (test: `processes::processes_contract_tests::fake_processes_obey_contract`)

## Repo

Every maker a contract suite is given hands back an absolute folder; the repo suite asserts `top` and the files suite `resolve_dir` against it as given. (test: `repo::repo_contract_tests::fake_repo_contract`, `files::files_contract_tests::fake_files_contract`)

- The repository maker returns an absolute `place`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The file maker returns an absolute `root`. (test: `files::files_contract_tests::fake_files_contract`)

## Repo::init(folder)

- It makes a git repository at folder and answers Ok(()). (test: `repo::repo_contract_tests::fake_repo_contract`)
- On a folder that is already a repository's top it answers Ok(()) and leaves the top and HEAD unchanged. (test: `repo::repo_contract_tests::fake_repo_contract`)
- On a missing folder, or a path that is a file, it answers Err(RepoError::NotAWorkingCopy) and makes nothing. (test: `repo::repo_contract_tests::fake_repo_contract`)
- On a subfolder of another repository it makes a nested repository: top(sub) is sub afterwards. (test: `repo::repo_contract_tests::fake_repo_contract`)
- It promises nothing about HEAD in a fresh repository.

## Repo::top

- The original working copy returns its own root. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The enclosing folder gives `NotAWorkingCopy`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- A folder that does not exist gives `NotAWorkingCopy`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The new copy returns its own root. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::resolve_revision

- `base` and `HEAD` resolve to distinct IDs. (test: `repo::repo_contract_tests::fake_repo_contract`)
- An unknown branch gives `None`. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::commits_between

- From base to tip, only the tip is returned. (test: `repo::repo_contract_tests::fake_repo_contract`)
- From tip to itself, the list is empty. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::commit_details

- The tip's only parent is the base. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The tip's author is the scenario person. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The tip's committer is the scenario person. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The tip message is `tip\n`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The base has no parents. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The base message is `base\n`. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::commit_signature

- The tip is `Unsigned` with neither signer nor key. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::file_bytes_at_revision

- An unknown full id gives `None`. (test: `repo::repo_contract_tests::fake_repo_contract`, `git_repo_contract`)
- At base, `a.txt` contains `one\n`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- At the tip, `a.txt` contains `one\ntwo\n`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- At base, `b.txt` gives `None`. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::read_no_follow_at_revision

- `path` is read from the top of the working copy, from the top folder or from a folder below it. (test: `repo::repo_contract_tests::fake_repo_contract`, `git_repo_contract`, through `repo_contract_read_no_follow::check_read_no_follow`)
- A file (100644) and an executable file (100755) give `Some(bytes)`, a file named `-run` included. (test: `repo::repo_contract_tests::fake_repo_contract`, `git_repo_contract`)
- Nothing at `path`, a link (not followed), a path under a link, a folder and a nested repository give `None`. (test: `repo::repo_contract_tests::fake_repo_contract`, `git_repo_contract`)
- A folder that is not a working copy, and a bad revision, give `file_bytes_at_revision`'s error, for a plain path and for `-run`. For an unknown full id, both methods give `None`. (test: `repo::repo_contract_tests::fake_repo_contract`, `git_repo_contract`)

## Repo::changes

- Against the base revision, only `a.txt` (changed) and `b.txt` (added) appear. (test: `repo::repo_contract_tests::fake_repo_contract`)
- Against `LastRevision`, only `a.txt` (changed) and `b.txt` (added) appear. (test: `repo::repo_contract_tests::fake_repo_contract`)
- Both comparisons include a patch. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::added_lines

- From base, filtering to `a.txt` returns only its range `2..4`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- From the tip, an empty filter returns only `a.txt` with range `3..4`. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::tracked_entries

- The original paths are `.gitignore`, `a.txt`, `b.txt` and `keep.txt`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- Each original entry has kind `File`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- Each original entry has state `CheckedOut`. (test: `repo::repo_contract_tests::fake_repo_contract`)
- The base copy contains only `.gitignore`, `a.txt` and `keep.txt`. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::untracked_entries

- The result lists the scenario's untracked paths in order (`u.txt` then `v.txt` in this fixture). (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::ignored_folders

- The result lists each ignored file's top folder with a trailing `/`, deduplicated in first-seen order (`build/` then `out/` from `build/x.o`, `out/tmp/x.o` and `out/y.o` in this fixture). (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::nested_repository_pins

- Without nested repositories the list is empty. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Repo::make_working_copy_at

- Creating a copy at the base revision succeeds. (test: `repo::repo_contract_tests::fake_repo_contract`)
- Reusing its destination gives `Failed`. (test: `repo::repo_contract_tests::fake_repo_contract`)

## Files

- On unix, a path under a folder that cannot be read gives `Other` whether the path exists or not. This takes precedence over the missing-path cases below for `read_bytes`, `read_text`, `read_info`, `read_link_info`, `resolve_file`, `resolve_dir`, `make_dir`, `make_dir_all`, `make_link` (link location), `copy_file` (source or destination), `remove_entry` and `remove_temp_file`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- On unix, `read_text` gives `Other` for both `hard/locked/in.txt` and `hard/locked/missing.txt`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## Files::read_text

- `notes.txt` returns `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- Its link returns the same text. (test: `files::files_contract_tests::fake_files_contract`)
- Invalid UTF-8 gives `NotText`. (test: `files::files_contract_tests::fake_files_contract`)
- A folder gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- A removed temporary file gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- A file path ending in a separator or `.` (`notes.txt/`, `notes.txt/.`) gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- On unix, the FIFO `hard/pipe` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## Files::read_head

- `notes.txt/` and `notes.txt/.` give `None`. (test: `files::files_contract_tests::fake_files_contract`)
- A limit of 3 returns `hel`. (test: `files::files_contract_tests::fake_files_contract`)
- A limit of 100 returns the whole file, `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- A final link gives `None`; a link in a folder on the way is followed and gives the file's bytes. (test: `files::files_contract_tests::fake_files_contract`)
- A folder gives `None`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing path gives `None`. (test: `files::files_contract_tests::fake_files_contract`)
- On unix, a path under a folder that cannot be read gives `None`. (test: `files::files_contract_tests::fake_files_contract`; `files_contract_locked`)
- On unix, the FIFO `hard/pipe` gives `None` without blocking. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## Files::read_no_follow

- A link with a trailing separator is not followed: `link/` (a link to a file) gives `NotAFolder`; `sub-link/` (a link to a folder) gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- Inside the supplied root, `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- Outside the supplied root, a path gives `Outside` even with a trailing `/` or `/.` (`notes.txt/` and `notes.txt/.` with `sub` as root). (test: `files::files_contract_tests::fake_files_contract`)
- A direct file returns the bytes of `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- A nested file returns the bytes of `inner\n`. (test: `files::files_contract_tests::fake_files_contract`)
- A final link gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- An intermediate link, or a file where the walk needs a folder, gives `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- A folder gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- A file outside the supplied root gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- A parent component in `sub/../notes.txt` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- A folder on the walk that cannot be opened gives `FolderUnreadable` naming it. On unix, `hard/locked/in.txt` gives `FolderUnreadable` naming `root/hard/locked`. (test: `files::files_contract_tests::fake_files_contract`; `files_contract_locked`)

## Files::read_single_link

Like `read_no_follow`, this walks the path part by part from the supplied root without following links. A link or a part replaced by a non-folder on the walk gives `Link`.

- A link count above one gives `HardLinked` even when both names are inside the supplied folder. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- Disk checks the opened handle before and after reading. A count of zero gives `Changed`; the fake has no open handle. (test: `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`, `read_if_linked_tests::read_if_linked_checks_link_counts_before_and_after`)
- With a count of 1 at both checks, `notes.txt` returns the bytes of `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- `hard/one.txt` and `hard/two.txt` both give `HardLinked`. (test: `files::files_contract_tests::fake_files_contract`)
- A final link (`link`), a middle link (`sub-link/inner.txt`) and a middle non-folder (`notes.txt/inner.txt`) give `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- `FolderUnreadable` names the folder the walk cannot open. On unix, `hard/locked/in.txt` names `root/hard/locked` whether the supplied folder is `root` or `root/hard/locked`. (test: `files::files_contract_tests::fake_files_contract`)
- A FIFO (`hard/pipe` on unix) or other non-regular file (`sub`) gives `NotAFile` without blocking. (test: `files::files_contract_tests::fake_files_contract`)
- `missing.txt` gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- With `sub` as root, `notes.txt` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)

## Files::read_still_linked

Walks and opens the path from the supplied folder without following links, just like `read_single_link`.

- The same walk refusals apply: `Link`, `Outside`, `NotAFile`, `NotFound` and `FolderUnreadable`. (tests: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- A count of one or more at both checks returns the bytes. Both `hard/one.txt` and `hard/two.txt` return `one\n`. (tests: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- A link count of zero on the opened file before or after the read gives `Changed`. (tests: `read_if_linked_tests::read_if_linked_checks_link_counts_before_and_after`, `files::fake_files_read_still_linked_tests::read_still_linked_checks_changes_and_accepts_hard_links`)

## Files::list

- The root lists only immediate entries in name order: `bin.dat`, `dangling`, `hard`, `link`, `notes.txt`, `sub`, `sub-link`. (test: `files::files_contract_tests::fake_files_contract`)
- Regular files have kind `File` and `hard` and `sub` have kind `Folder`. (test: `files::files_contract_tests::fake_files_contract`)
- All three links have kind `Link`, including `dangling` whose target `gone` is missing. (test: `files::files_contract_tests::fake_files_contract`)
- `sub` lists only the file `inner.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- `notes.txt`, `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing folder gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- A removed temporary folder gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- A folder that exists but cannot be read gives `Other`. (test: `files::files_contract_tests::fake_files_contract`)
- On unix, listing a folder under one that cannot be read gives `Other`. (test: `files::files_contract_tests::fake_files_contract`; `files_contract_locked`)
- On unix, the FIFO `hard/pipe` is listed in `hard` with kind `Other`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## Files::resolve_dir

- `sub/` and `sub/.` resolve to `sub` under the canonical root. (test: `files::files_contract_tests::fake_files_contract`)
- The root resolves to itself. (test: `files::files_contract_tests::fake_files_contract`)
- On unix, a folder that cannot be read still resolves, but a path under it gives `Other` whether it exists or not. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- `sub` and `sub-link` resolve to the same absolute path under the root, `sub`. (test: `files::files_contract_tests::fake_files_contract`)
- `notes.txt`, `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)

## Files::make_temp_dir

- Two calls with `contract` create distinct folders. (test: `files::files_contract_tests::fake_files_contract`)
- Both names start with `cctao-contract-`. (test: `files::files_contract_tests::fake_files_contract`)
- The first folder lists no entries. (test: `files::files_contract_tests::fake_files_contract`)

## Files::write_new_file

- `write_new_file(dir, name, bytes, mode)` takes `mode: Option<u32>`. With `None`, it creates the file with the default permissions. (test: `files::files_contract_tests::fake_files_contract`; `files_contract::disk_default_mode_matches_file_create`)
- On unix, `Some(m)` gives back exactly `m` for both `0o777` and `0o640`. (test: `files::files_contract_tests::fake_files_contract`; `files_contract_modes`)
- Through a link, `read_info` gives the target's mode and `read_link_info` the link's own mode. (test: `files::files_contract_tests::fake_files_contract`; `files_contract_modes`)
- `rename` and `append` keep the mode. (test: `files::files_contract_tests::fake_files_contract`; `files_contract_modes`)
- A failed write leaves no new file. (test: `files::fake_files_with_short_write_tests::short_write_on_write_new_file_make_temp_file_copy_file_not_append`; `write_new_through_tests::write_new_through_orders_operations_and_cleans_up_failures`)

- On unix, a folder that cannot be read or a path under it gives `Other`. Nothing is written. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`, `files::fake_files_with_unreadable_folder_tests::locked_refusals_change_nothing`)
- A folder given as `notes.txt/` gives `NotAFolder`; a folder given as `new/.` gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- Writing `x.txt` through `sub/.` makes `x` readable at both the returned path and `sub/x.txt`; the suite then removes `sub/x.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- Writing `abc` to `probe.txt` in a new temporary folder returns `dir/probe.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- The new file reads back as `abc`. (test: `files::files_contract_tests::fake_files_contract`)
- The folder lists only `probe.txt` with kind `File`. (test: `files::files_contract_tests::fake_files_contract`)
- Writing `probe.txt` again gives `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- The failed write leaves `abc` intact. (test: `files::files_contract_tests::fake_files_contract`)
- An empty name gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- The name `.` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- The name `..` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- The name `../x` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- The name `a/b` gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- An absolute name gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing folder gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- Using `notes.txt` as the folder gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- Removing the temporary folder containing the file succeeds. (test: `files::files_contract_tests::fake_files_contract`)
- Reading the file after folder removal gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)

## Files::remove_temp_dir

- On unix, a folder that cannot be read or a path under it gives `Other`. Nothing is removed. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`, `files::fake_files_with_unreadable_folder_tests::locked_refusals_change_nothing`)
- `notes.txt/` and `notes.txt/.` give `NotAFolder`; `new/.` gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- Removing each created folder succeeds. (test: `files::files_contract_tests::fake_files_contract`)
- Removing the same folder twice gives `NotFound` on the second call. (test: `files::files_contract_tests::fake_files_contract`)

## Files::make_temp_file

- Two calls with the same arguments create distinct files. (test: `files::files_contract_tests::fake_files_contract`)
- The first name starts with `cctao-contract-`. (test: `files::files_contract_tests::fake_files_contract`)
- The first name ends in `.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- The first file reads back as `abc`. (test: `files::files_contract_tests::fake_files_contract`)

## Files::remove_temp_file

- `notes.txt/` and `notes.txt/.` give `NotAFolder` and leave the file intact; `sub/.` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- Removing each created file succeeds. (test: `files::files_contract_tests::fake_files_contract`)
- Removing the same file twice gives `NotFound` on the second call. (test: `files::files_contract_tests::fake_files_contract`)

## Files::read_bytes

- `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `notes.txt` returns the bytes of `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- A link to `notes.txt` returns the same bytes. (test: `files::files_contract_tests::fake_files_contract`)
- `bin.dat` returns `[0xff, 0xfe, 0x00]` without UTF-8 decoding. (test: `files::files_contract_tests::fake_files_contract`)
- A folder gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- On unix, the FIFO `hard/pipe` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## Files::read_info

- `notes.txt` and its link both give kind `File` and length 6. (test: `files::files_contract_tests::fake_files_contract`)
- `sub` and its link both give kind `Folder` and length 0. (test: `files::files_contract_tests::fake_files_contract`)
- `sub/` and `sub/.` give kind `Folder`. (test: `files::files_contract_tests::fake_files_contract`)
- `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- On unix, the FIFO `hard/pipe` gives kind `Other` and length 0, and `read_link_info` gives the same. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
- On unix, the FIFO `hard/pipe`, which both contract makers give mode `0o600`, gives mode `Some(0o600)`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## Files::read_link_info

- `notes.txt` gives kind `File` and length 6. (test: `files::files_contract_tests::fake_files_contract`)
- `sub` gives kind `Folder`. (test: `files::files_contract_tests::fake_files_contract`)
- `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- A final symbolic link or junction gives `Link` and length 0. (test: `files::files_contract_tests::fake_files_contract`)
- On Windows a hard link made by `make_link` to a file gives `File` with the file’s byte length. (test: `files::files_contract_tests::fake_files_contract`)
- The trailing separator in `sub-link/` follows the link and gives kind `Folder`. (test: `files::files_contract_tests::fake_files_contract`)
- An intermediate link is followed: `sub-link/inner.txt` gives kind `File` and length 6. (test: `files::files_contract_tests::fake_files_contract`)
- A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)

## Files::resolve_file

- `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `notes.txt` and its link both resolve to the canonical path of `notes.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- `sub-link/inner.txt` resolves to `sub/inner.txt` under the canonical root. (test: `files::files_contract_tests::fake_files_contract`)
- A folder gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing path gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- On unix, the FIFO `hard/pipe` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## Files::make_dir

- `new/` creates the folder. (test: `files::files_contract_tests::fake_files_contract`)
- A new name ending in a `.` component (`new/.`, `new/./`) gives `NotFound` and creates nothing, on every OS. (test: `files::files_contract_tests::fake_files_contract`)
- `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- `sub/`, `sub/.` and `sub-link/` give `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- A new folder is empty. (test: `files::files_contract_tests::fake_files_contract`)
- An existing folder gives `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- A link to a folder gives `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing parent gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- A file as the parent gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)

## Files::make_dir_all

- `notes.txt/` and `notes.txt/.` give `NotAFolder`; `sub/` and `sub/.` give `Ok(())`; `new/.` gives `NotFound` and creates nothing. (test: `files::files_contract_tests::fake_files_contract`)
- `notes.txt/sub/.` gives `NotAFolder` and creates nothing; `notes.txt` remains a six-byte `File`. (test: `files::files_contract_tests::fake_files_contract`)
- Creating `a/b/c` also creates the missing parents. (test: `files::files_contract_tests::fake_files_contract`)
- An existing folder gives `Ok(())`. (test: `files::files_contract_tests::fake_files_contract`)
- A link to a folder gives `Ok(())`. (test: `files::files_contract_tests::fake_files_contract`)
- A file at the requested path gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- A file as the parent gives `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)

## Files::make_link

- A target given as `notes.txt/` or `notes.txt/.` (a file marked as a folder) gives `NotAFolder` and makes no link. (test: `files::files_contract_tests::fake_files_contract`)
- A new destination `new/` gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- A new destination ending in a `.` component (`new/.`, `new/./`) gives `NotFound` and creates nothing, on every OS. (test: `files::files_contract_tests::fake_files_contract`)
- Destinations `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- Destinations `sub/`, `sub/.` and `sub-link/` give `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- A link to the absolute path of `notes.txt` reads back as `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- Listing a link to the absolute path of `sub` gives only `inner.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- A relative target gives `Outside`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing absolute target gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- Neither invalid target leaves a link behind. (test: `files::files_contract_tests::fake_files_contract`)
- Reusing the folder link’s name gives `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing parent of the link gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)

## Files::copy_file

- A source given as `notes.txt/` or `notes.txt/.` (a file marked as a folder) gives `NotAFolder` and makes nothing. (test: `files::files_contract_tests::fake_files_contract`)
- A new destination `new/` gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- A new destination ending in a `.` component (`new/.`, `new/./`) gives `NotFound` and creates nothing, on every OS. (test: `files::files_contract_tests::fake_files_contract`)
- Destinations `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files::files_contract_tests::fake_files_contract`)
- Destinations `sub/`, `sub/.` and `sub-link/` give `Exists`. (test: `files::files_contract_tests::fake_files_contract`)
- Copying `notes.txt` leaves both source and copy with the bytes of `hello\n`. (test: `files::files_contract_tests::fake_files_contract`)
- A link at `from` is followed and the copy contains the target’s bytes. (test: `files::files_contract_tests::fake_files_contract`)
- An existing file at `to` gives `Exists` and keeps its bytes. (test: `files::files_contract_tests::fake_files_contract`)
- A folder at `from` gives `NotAFile`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing source gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- A missing destination parent gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)
- On unix, the FIFO `hard/pipe` at `from` gives `NotAFile` and makes no copy. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)

## Files::rename

- rename(from, to) moves the entry at from to to, replacing an existing non-folder destination, as std::fs::rename does. (test: `files::files_contract_tests::fake_files_contract`)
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

## Files::append

- Append adds bytes at the end of an existing file, creates a missing file and never follows a final link. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract`)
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
- Swapped after the look: Link / Changed (unix) / NotAFile. (Disk: `opened_append_refusal_tests::opened_append_refusal_cases`, `integration::append_file_tests::append_file_refuses_a_swap_after_the_look`)

## Files::remove_entry

- `notes.txt/` and `notes.txt/.` give `NotAFolder` and leave the file intact. (test: `files::files_contract_tests::fake_files_contract`)
- A folder link with a trailing separator (`sub-link/`, `empty-link/`) gives `NotAFolder` and leaves the link and target intact. (test: `files::files_contract_tests::fake_files_contract`)
- `new/` and `empty/.` give `Ok(())` and remove the empty folder. (test: `files::files_contract_tests::fake_files_contract`)
- Nonempty `sub/` gives `Other` and retains `inner.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- Removing a file link leaves the target’s bytes intact. (test: `files::files_contract_tests::fake_files_contract`)
- Removing a folder link leaves the target and its contents intact. (test: `files::files_contract_tests::fake_files_contract`)
- Removing a file leaves no entry at its path. (test: `files::files_contract_tests::fake_files_contract`)
- Removing an empty folder leaves no entry at its path. (test: `files::files_contract_tests::fake_files_contract`)
- A nonempty folder gives `Other` and retains its file. (test: `files::files_contract_tests::fake_files_contract`)
- A missing entry gives `NotFound`. (test: `files::files_contract_tests::fake_files_contract`)

## FileInfo

- FileInfo.identity is Some((dev, ino)) where the platform gives one, else None. (test: `files::files_contract_tests::fake_files_contract`, `files_contract::disk_obeys_contract` on unix, `files_contract::disk_ignores_mode` off unix)
- `len` is the byte length of a `File` and 0 for a `Folder` or a `Link`. (test: `files::files_contract_tests::fake_files_contract`)
- `FileInfo { kind: FileKind, len: u64, identity: Option<(u64, u64)>, mode: Option<u32>, reparse_point: bool }` reports `File` and a byte length of 6 for `notes.txt`. (test: `files::files_contract_tests::fake_files_contract`)
- On Windows `Disk` reports `reparse_point` as true when `FILE_ATTRIBUTE_REPARSE_POINT` is set, whatever the tag. `read_info` reports the target’s flag and `read_link_info` the entry’s own. (test: `files_contract::disk_obeys_contract` on Windows)
- Off Windows `Disk` reports `reparse_point` as false through both reads. (test: `files_contract::disk_obeys_contract`)
- On every platform the fake keeps the given `reparse_point` value for each entry and defaults to false. (test: `files::files_contract_tests::fake_files_contract`)
- On disk, `mode` is `Some(st_mode & 0o777)` on unix and `None` elsewhere. (test: `files_contract::disk_obeys_contract`; `files_contract::disk_ignores_mode`)
- The fake reports `Some` for `mode` on every platform. (test: `files::fake_files_write_new_tests::write_new_file_modes`)

## Clock::now

- Successive readings never go backwards. (test: `clock::clock_contract_tests::fake_clock_obeys_contract`)

## Clock::sleep

- Sleeping for 20 ms advances `now` by at least 20 ms. (test: `clock::clock_contract_tests::fake_clock_obeys_contract`)
- Sleeping for zero returns without moving `now` backwards. (test: `clock::clock_contract_tests::fake_clock_obeys_contract`)

## Clock::wall_secs

- The reading exceeds 1,600,000,000 Unix seconds. (test: `clock::clock_contract_tests::fake_clock_obeys_contract`)
- The reading does not decrease after a 20 ms sleep. (test: `clock::clock_contract_tests::fake_clock_obeys_contract`)

## Clock for &C

- `&C` is a Clock for any Clock C, sized or not (`&dyn Clock` included): `now`, `sleep` and `wall_secs` give the referent's answers. (test: `clock::clock_for_ref_tests::clock_for_ref_forwards_to_referent`)

## LineRange

- `start` is the first line of the run, counted from 1; `end` is the line after the last, so the run is end-exclusive (`{ start: 2, end: 4 }` is lines 2 and 3). (test: `repo::repo_contract_tests::fake_repo_contract`)

## Cmd::new

- An `&str` sets the program name. (test: `processes::cmd_new_tests::program_from_str`)
- A `PathBuf` sets the full program path. (test: `processes::cmd_new_tests::program_from_path_buf`)
- `args`, `env`, `env_remove` and `stdin` start empty; `cwd` and `timeout` start as `None`. (test: `processes::cmd_new_tests::everything_but_the_program_is_empty_or_none`)

## Cmd (derived PartialEq/Clone)

- A clone equals the original. (test: `processes::cmd_tests::a_clone_is_equal`)
- Changing any one field makes two commands unequal. (test: `processes::cmd_tests::each_field_takes_part_in_equality`)

## Output

- A clone equals the original. (test: `processes::output_tests::a_clone_is_equal`)
- A signal (`code: None`) differs from exit code zero. (test: `processes::output_tests::killed_by_a_signal_differs_from_exit_zero`)
- Changing either `stdout` or `stderr` makes two outputs unequal. (test: `processes::output_tests::each_stream_takes_part_in_equality`)

## ProcError

- `NotFound` carries the program name. (test: `processes::proc_error_tests::not_found_carries_the_program`)
- `Spawn` carries the program name and the I/O error. (test: `processes::proc_error_tests::spawn_carries_the_program_and_the_io_error`)
- `TimedOut` carries the program name and the timeout. (test: `processes::proc_error_tests::timed_out_carries_the_program_and_the_timeout`)

## ProcError Display

- `NotFound` displays `<program>: not found`. (test: `processes::proc_error_display_tests::not_found_names_the_program`)
- `Spawn` displays `<program>: could not run: <I/O error>`. (test: `processes::proc_error_display_tests::spawn_names_the_program_and_the_io_error`)
- `TimedOut` displays `<program>: timed out after 1.5s` for 1,500 ms. (test: `processes::proc_error_display_tests::timed_out_names_the_program_and_the_timeout`)

## ProcError source

- `Spawn` returns the I/O error as its source. (test: `processes::proc_error_source_tests::spawn_has_the_io_error_as_source`)
- `NotFound` has no source. (test: `processes::proc_error_source_tests::not_found_has_no_source`)
- `TimedOut` has no source. (test: `processes::proc_error_source_tests::timed_out_has_no_source`)

## RepoError Display

- `NotAWorkingCopy` displays `not a working copy`. (test: `repo::repo_error_display_tests::repo_error_display`)
- `Unavailable` displays `version control unavailable`. (test: `repo::repo_error_display_tests::repo_error_display`)
- `Stopped` displays its message. (test: `repo::repo_error_display_tests::repo_error_display`)
- `Failed` displays only its message, without the exit status. (test: `repo::repo_error_display_tests::repo_error_display`)

## FileError Display

- `NotFound` displays `no such file or folder`. (test: `files::file_error_display_tests::file_error_display`)
- `NotText` displays `not UTF-8 text`. (test: `files::file_error_display_tests::file_error_display`)
- `NotAFile` displays `not a regular file`. (test: `files::file_error_display_tests::file_error_display`)
- `NotAFolder` displays `not a folder`. (test: `files::file_error_display_tests::file_error_display`)
- `Link` displays `a link, not followed`. (test: `files::file_error_display_tests::file_error_display`)
- `Outside` displays `outside the folder`. (test: `files::file_error_display_tests::file_error_display`)
- `Changed` displays `changed while it was opened`. (test: `files::file_error_display_tests::file_error_display`)
- `HardLinked` displays `more than one hard link`. (test: `files::file_error_display_tests::file_error_display`)
- `FolderUnreadable(p)` displays `cannot open folder <p>`. (test: `files::file_error_display_tests::file_error_display`)
- `Exists` displays `already exists`. (test: `files::file_error_display_tests::file_error_display`)
- `Other` displays only its message. (test: `files::file_error_display_tests::file_error_display`)

## FileError source

- Every `FileError` variant has no source. (test: `files::file_error_source_tests::file_error_has_no_source`)

## RepoError source

- Every `RepoError` variant has no source. (test: `repo::repo_error_source_tests::repo_error_has_no_source`)

## Choices

Chose: Clock is `now() -> Duration`, monotonic since the clock's own origin, `sleep(Duration)` and `wall_secs() -> u64` (Unix seconds). `now` alone cannot serve procio's wait_deadline, which waits between polls, nor report's today, which needs a calendar day; these three are the least that serve both. A fake's sleep advances its own time. (test: `clock::clock_contract_tests::fake_clock_sleep_advances_elapsed_and_wall_time`)

The plain types with no function (PathEnv, Oid and the other Repo types, DirEntry, FileKind) have no conditions and no tests.
