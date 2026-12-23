# host: conditions

Disk checks a folder marker (a trailing separator, or a separator then `.`) itself on every OS, Windows `\\?\` paths included. A path built with `Path::join` onto a `\\?\` path has lost its marker before Disk sees it; the contract rows build marked paths as text.

A marked path also loses its interior `.` parts after the first component (`dir/./sub/.` names `dir/sub`); a Windows prefix (`\\?\`, `\\.\`, UNC) is kept as it is.

Disk makes one OS call on the path without its marker, with one exception: when `read_no_follow`, `read_single_link` or `make_dir` has already refused a marked path, or `make_dir_all`'s stat or create has given `NotFound`, Disk looks once more (`read_info`, `is_dir`, the ancestors' `is_file`) only to name the refusal. The second look can change which refusal is given, never turn a refusal into a success.

## Disk::read_text

- A file path ending in a separator or `.` (`notes.txt/`, `notes.txt/.`) gives `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- `notes.txt` returns `hello\n`. (test: `files_contract::disk_obeys_contract`)
- Its link returns the same text. (test: `files_contract::disk_obeys_contract`)
- Invalid UTF-8 gives `NotText`. (test: `files_contract::disk_obeys_contract`)
- A folder gives `NotAFile`. (test: `files_contract::disk_obeys_contract`)
- A missing path gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- A removed temporary file gives `NotFound`. (test: `files_contract::disk_obeys_contract`)

## Disk::read_head

- `notes.txt/` and `notes.txt/.` give `None`. (test: `files_contract::disk_obeys_contract`)
- A limit of 3 returns `hel`. (test: `files_contract::disk_obeys_contract`)
- A limit of 100 returns the whole file, `hello\n`. (test: `files_contract::disk_obeys_contract`)
- A final link gives `None`; a link in a folder on the way is followed and gives the file's bytes. (test: `files_contract::disk_obeys_contract`)
- A folder gives `None`. (test: `files_contract::disk_obeys_contract`)
- A missing path gives `None`. (test: `files_contract::disk_obeys_contract`)
- On unix, a path under a folder that cannot be read gives `None`. (test: `files_contract::disk_obeys_contract`)

## Disk::read_no_follow

- A link with a trailing separator is not followed: `link/` (a link to a file) gives `NotAFolder`; `sub-link/` (a link to a folder) gives `Link`. (test: `files_contract::disk_obeys_contract`)
- Inside the supplied root, `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- Outside the supplied root, a path gives `Outside` even with a trailing `/` or `/.` (`notes.txt/` and `notes.txt/.` with `sub` as root). (test: `files_contract::disk_obeys_contract`)
- A direct file returns the bytes of `hello\n`. (test: `files_contract::disk_obeys_contract`)
- A nested file returns the bytes of `inner\n`. (test: `files_contract::disk_obeys_contract`)
- A final link gives `Link`. (test: `files_contract::disk_obeys_contract`)
- An intermediate link gives `Link`. (test: `files_contract::disk_obeys_contract`)
- A file in the middle of the path (`notes.txt/inner.txt`) gives `Link`. (test: `files_contract::disk_obeys_contract`)
- A folder gives `NotAFile`. (test: `files_contract::disk_obeys_contract`)
- A missing path gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- A file outside the supplied root gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- A parent component in `sub/../notes.txt` gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- `FolderUnreadable` names the root or a middle folder the walk cannot open. On unix, `hard/locked/in.txt` gives `FolderUnreadable` naming `root/hard/locked`. (test: `files_contract::disk_obeys_contract`)
- On unix, replacing an ancestor or the supplied folder itself with a link gives `Link`. (test: `read_no_follow_unix::read_no_follow_refuses_what_the_walk_must_not_follow`)
- On unix, a FIFO with or without a writer gives `NotAFile` without blocking. (test: `read_no_follow_unix::read_no_follow_refuses_what_the_walk_must_not_follow`)
- On unix, a file the caller cannot read gives `Other`. (test: `read_no_follow_unix::read_no_follow_refuses_what_the_walk_must_not_follow`)
- On unix, a missing middle folder gives `NotFound`. (test: `read_no_follow_unix::read_no_follow_refuses_what_the_walk_must_not_follow`)
- On Windows, an ancestor held exclusively gives `FolderUnreadable` naming that ancestor. (test: `read_no_follow_windows::an_exclusively_held_ancestor_is_folder_unreadable`)

## Disk::read_single_link

Disk uses the same `open_no_follow` walk as `read_no_follow`, then counts links on the opened handle before and after the read. On unix it reads `nlink`. On Windows it calls `GetFileInformationByHandleEx` for `FILE_STANDARD_INFO` on the followed read handle; delete pending counts as 0. This Windows call is the only new unsafe code in host for this read.

- With one link at both checks, `notes.txt` returns the bytes of `hello\n`. (test: `files_contract::disk_obeys_contract`)
- A count above 1 gives `HardLinked` for both `hard/one.txt` and `hard/two.txt`. (test: `files_contract::disk_obeys_contract`)
- A count of 0 gives `Changed` if the file is removed or renamed over after open. A file that gains a hard link after open gives `HardLinked`. (test: `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`)
- A failure to read the link count (unix `nlink` from the handle's metadata; Windows `GetFileInformationByHandleEx`) gives `Other`. (test: `read_if_single_link_tests::rejects_failed_or_changed_link_counts`, row "count lookup fails")
- The count is checked again after the read: a file removed, renamed over or hard linked during the read gives `Changed` or `HardLinked`, and its bytes are not returned. (test: `read_if_single_link_tests::rejects_failed_or_changed_link_counts`, rows "last link lost" and "second link added"; `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`)
- `link`, `sub-link/inner.txt` and `notes.txt/inner.txt` give `Link`. (test: `files_contract::disk_obeys_contract`)
- On unix, `hard/locked/in.txt` gives `FolderUnreadable` naming `root/hard/locked` whether the walk starts at `root` or `root/hard/locked`. No row covers this on Windows. (test: `files_contract::disk_obeys_contract`)
- On unix, the FIFO `hard/pipe` gives `NotAFile` without blocking. (test: `files_contract::disk_obeys_contract`)
- The folder `sub` gives `NotAFile`. (test: `files_contract::disk_obeys_contract`)
- `missing.txt` gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- With `sub` as root, `notes.txt` gives `Outside`. (test: `files_contract::disk_obeys_contract`)

## Disk::list

- The root lists only immediate entries in name order: `bin.dat`, `hard`, `link`, `notes.txt`, `sub`, `sub-link`. (test: `files_contract::disk_obeys_contract`)
- Regular files have kind `File` and `sub` has kind `Folder`. (test: `files_contract::disk_obeys_contract`)
- Both links have kind `Link` rather than the target kind. (test: `files_contract::disk_obeys_contract`)
- `sub` lists only the file `inner.txt`. (test: `files_contract::disk_obeys_contract`)
- `notes.txt`, `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- A missing folder gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- A removed temporary folder gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- A folder whose permissions refuse reading gives `Other` with the OS message (`resolve_dir` succeeds; `read_dir` fails). On unix, listing a folder under it also gives `Other`. (test: `files_contract::disk_obeys_contract`)

## Disk::resolve_dir

- `sub/` and `sub/.` resolve to `sub` under the canonical root. (test: `files_contract::disk_obeys_contract`)
- The root resolves to itself. (test: `files_contract::disk_obeys_contract`)
- On unix, a folder that cannot be read still resolves, but a path under it gives `Other`. (test: `files_contract::disk_obeys_contract`)
- `sub` and `sub-link` resolve to the same absolute path under the root, `sub`. (test: `files_contract::disk_obeys_contract`)
- `notes.txt`, `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- A missing path gives `NotFound`. (test: `files_contract::disk_obeys_contract`)

## Disk::make_temp_dir

- Two calls with `contract` create distinct folders. (test: `files_contract::disk_obeys_contract`)
- Both names start with `cctao-contract-`. (test: `files_contract::disk_obeys_contract`)
- The first folder lists no entries. (test: `files_contract::disk_obeys_contract`)

## Disk::write_new_file

- On unix, `write_new_file(dir, name, bytes, Some(m))` creates the file at `0o600`, sets `0o600` through the handle before the first byte and sets exactly `m` after the last byte. (test: `write_new_through_tests::write_new_through_orders_operations_and_cleans_up_failures`)
- A failed write or mode set removes the file the call created, never an existing file. (test: `write_new_through_tests::write_new_through_orders_operations_and_cleans_up_failures`)
- On unix, with `None`, the mode matches that of a file made by `File::create` in the same folder. (test: `files_contract::disk_default_mode_matches_file_create`)
- Off unix, `Some(m)` creates the file as `None` does and `mode` reads back as `None`. (test: `files_contract::disk_ignores_mode`)

- On unix, a folder that cannot be read or a path under it gives `Other`. Nothing is written. (test: `files_contract::disk_obeys_contract`)
- A folder given as `notes.txt/` gives `NotAFolder`; a folder given as `new/.` gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- On a folder given as `sub/.`, the returned path reads back the bytes written. (test: `files_contract::disk_obeys_contract`)
- Writing `abc` to `probe.txt` in a new temporary folder returns `dir/probe.txt`. (test: `files_contract::disk_obeys_contract`)
- The new file reads back as `abc`. (test: `files_contract::disk_obeys_contract`)
- The folder lists only `probe.txt` with kind `File`. (test: `files_contract::disk_obeys_contract`)
- Writing `probe.txt` again gives `Exists`. (test: `files_contract::disk_obeys_contract`)
- The failed write leaves `abc` intact. (test: `files_contract::disk_obeys_contract`)
- An empty name gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- The name `.` gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- The name `..` gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- The name `../x` gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- The name `a/b` gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- An absolute name gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- A missing folder gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- Using `notes.txt` as the folder gives `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- Removing the temporary folder containing the file succeeds. (test: `files_contract::disk_obeys_contract`)
- Reading the file after folder removal gives `NotFound`. (test: `files_contract::disk_obeys_contract`)

## Disk::remove_temp_dir

- On unix, a folder that cannot be read or a path under it gives `Other`. Nothing is removed. (test: `files_contract::disk_obeys_contract`)
- `notes.txt/` and `notes.txt/.` give `NotAFolder`; `new/.` gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- Removing each created folder succeeds. (test: `files_contract::disk_obeys_contract`)
- A folder holding files and subfolders is removed whole, and so is a folder in which a `write_new_file` has failed with `Exists`. (test: `temp_cleanup::remove_temp_dir_cleans_populated_folders_and_failed_writes`)
- Removing the same folder twice gives `NotFound` on the second call. (test: `files_contract::disk_obeys_contract`)

- A link at the root gives `NotAFolder`. (test: `files_contract::removal_leaves_link_targets_intact`)
- Removing a tree unlinks its file and folder links without touching their targets. (test: `files_contract::removal_leaves_link_targets_intact`)

## Disk::make_temp_file

- Two calls with the same arguments create distinct files. (test: `files_contract::disk_obeys_contract`)
- The first name starts with `cctao-contract-`. (test: `files_contract::disk_obeys_contract`)
- The first name ends in `.txt`. (test: `files_contract::disk_obeys_contract`)
- The first file reads back as `abc`. (test: `files_contract::disk_obeys_contract`)

## Disk::remove_temp_file

- `notes.txt/` and `notes.txt/.` give `NotAFolder` and leave the file intact; `sub/.` gives `NotAFile`. (test: `files_contract::disk_obeys_contract`)
- Removing each created file succeeds. (test: `files_contract::disk_obeys_contract`)
- Removing the same file twice gives `NotFound` on the second call. (test: `files_contract::disk_obeys_contract`)

- A folder gives `NotAFile`. (test: `files_contract::removal_leaves_link_targets_intact`)

## Disk::read_bytes

- `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- `notes.txt` returns the bytes of `hello\n`. (test: `files_contract::disk_obeys_contract`)
- A link to `notes.txt` returns the same bytes. (test: `files_contract::disk_obeys_contract`)
- `bin.dat` returns `[0xff, 0xfe, 0x00]` without UTF-8 decoding. (test: `files_contract::disk_obeys_contract`)
- A folder gives `NotAFile`. (test: `files_contract::disk_obeys_contract`)
- A missing path gives `NotFound`. (test: `files_contract::disk_obeys_contract`)

## Disk::read_info

- `notes.txt` and its link both give kind `File` and length 6. (test: `files_contract::disk_obeys_contract`)
- `sub` and its link both give kind `Folder` and length 0. (test: `files_contract::disk_obeys_contract`)
- `sub/` and `sub/.` give kind `Folder`. (test: `files_contract::disk_obeys_contract`)
- `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- A missing path gives `NotFound`. (test: `files_contract::disk_obeys_contract`)

## Disk::read_link_info

- `notes.txt` gives kind `File` and length 6. (test: `files_contract::disk_obeys_contract`)
- `sub` gives kind `Folder` and length 0. (test: `files_contract::disk_obeys_contract`)
- `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- A final symbolic link or junction gives `Link` and length 0. (test: `files_contract::disk_obeys_contract`)
- On Windows a hard link made by `make_link` to a file gives `File` with the file’s byte length. (test: `files_contract::disk_obeys_contract`)
- The trailing separator in `sub-link/` follows the link and gives kind `Folder`. (test: `files_contract::disk_obeys_contract`)
- An intermediate link is followed: `sub-link/inner.txt` gives kind `File` and length 6. (test: `files_contract::disk_obeys_contract`)
- A missing path gives `NotFound`. (test: `files_contract::disk_obeys_contract`)

## Disk::resolve_file

- `notes.txt/` and `notes.txt/.` give `NotAFolder` rather than the canonical file path. (test: `files_contract::disk_obeys_contract`)
- `notes.txt` and its link both resolve to the canonical path of `notes.txt`. (test: `files_contract::disk_obeys_contract`)
- `sub-link/inner.txt` resolves to `sub/inner.txt` under the canonical root. (test: `files_contract::disk_obeys_contract`)
- A folder gives `NotAFile`. (test: `files_contract::disk_obeys_contract`)
- A missing path gives `NotFound`. (test: `files_contract::disk_obeys_contract`)

## Disk::make_dir

- `new/` creates the folder. (test: `files_contract::disk_obeys_contract`)
- A new name ending in a `.` component (`new/.`, `new/./`) gives `NotFound` and creates nothing, on every OS. (test: `files_contract::disk_obeys_contract`)
- `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- `sub/`, `sub/.` and `sub-link/` give `Exists`. (test: `files_contract::disk_obeys_contract`)
- A new folder is empty. (test: `files_contract::disk_obeys_contract`)
- An existing folder gives `Exists`. (test: `files_contract::disk_obeys_contract`)
- A link to a folder gives `Exists`. (test: `files_contract::disk_obeys_contract`)
- A missing parent gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- A file as the parent gives `NotAFolder`. (test: `files_contract::disk_obeys_contract`)

## Disk::make_dir_all

- `notes.txt/` and `notes.txt/.` give `NotAFolder`; `sub/` and `sub/.` give `Ok(())`; `new/.` gives `NotFound` and creates nothing. (test: `files_contract::disk_obeys_contract`)
- `notes.txt/sub/.` gives `NotAFolder` and creates nothing. (test: `files_contract::disk_obeys_contract`)
- Creating `a/b/c` also creates the missing parents. (test: `files_contract::disk_obeys_contract`)
- An existing folder gives `Ok(())`. (test: `files_contract::disk_obeys_contract`)
- A link to a folder gives `Ok(())`. (test: `files_contract::disk_obeys_contract`)
- A file at the requested path gives `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- A file as the parent gives `NotAFolder`. (test: `files_contract::disk_obeys_contract`)

## Disk::make_link

- A target given as `notes.txt/` or `notes.txt/.` (a file marked as a folder) gives `NotAFolder` and makes no link. (test: `files_contract::disk_obeys_contract`)
- On unix `make_link` stores the target text as given, marker included; on Windows the junction or hard link is made to the target without its marker.
- A new destination `new/` gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- A new destination ending in a `.` component (`new/.`, `new/./`) gives `NotFound` and creates nothing, on every OS. (test: `files_contract::disk_obeys_contract`)
- Destinations `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- Destinations `sub/`, `sub/.` and `sub-link/` give `Exists`. (test: `files_contract::disk_obeys_contract`)
- A link to the absolute path of `notes.txt` reads back as `hello\n`. (test: `files_contract::disk_obeys_contract`)
- Listing a link to the absolute path of `sub` gives only `inner.txt`. (test: `files_contract::disk_obeys_contract`)
- A relative target gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- A missing absolute target gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- Neither invalid target leaves a link behind. (test: `files_contract::disk_obeys_contract`)
- Reusing the folder link’s name gives `Exists`. (test: `files_contract::disk_obeys_contract`)
- A missing parent of the link gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- On unix the new symbolic link to a folder has kind `Link` and its target has kind `Folder`. (test: `files_contract::disk_obeys_contract`)
- On Windows the hard link to a file reads as `File` with length 4 and contents `keep`. (test: `links_windows::hard_link_and_junction_leave_their_targets_intact`)
- On Windows the junction to a folder reads as `Link` with `read_link_info` and `Folder` with `read_info`. (test: `links_windows::hard_link_and_junction_leave_their_targets_intact`)

## Disk::copy_file

- A source given as `notes.txt/` or `notes.txt/.` (a file marked as a folder) gives `NotAFolder` and makes nothing. (test: `files_contract::disk_obeys_contract`)
- A new destination `new/` gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- A new destination ending in a `.` component (`new/.`, `new/./`) gives `NotFound` and creates nothing, on every OS. (test: `files_contract::disk_obeys_contract`)
- Destinations `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- Destinations `sub/`, `sub/.` and `sub-link/` give `Exists`. (test: `files_contract::disk_obeys_contract`)
- Copying `notes.txt` leaves both source and copy with the bytes of `hello\n`. (test: `files_contract::disk_obeys_contract`)
- A link at `from` is followed and the copy contains the target’s bytes. (test: `files_contract::disk_obeys_contract`)
- An existing file at `to` gives `Exists` and keeps its bytes. (test: `files_contract::disk_obeys_contract`)
- A folder at `from` gives `NotAFile`. (test: `files_contract::disk_obeys_contract`)
- A missing source gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- A missing destination parent gives `NotFound`. (test: `files_contract::disk_obeys_contract`)

## Disk::rename

- rename checks its source as copy_file does, then fs::rename on the unmarked path, so a link is moved itself and its target left alone. (test: `files_contract::disk_obeys_contract`)
- Source missing: NotFound. (test: `files_contract::disk_obeys_contract`)
- Source is a folder: NotAFile. (test: `files_contract::disk_obeys_contract`)
- Source marked, names a file: NotAFolder. (test: `files_contract::disk_obeys_contract`)
- Destination is a folder: NotAFile (a link to a folder too). (test: `files_contract::disk_obeys_contract`)
- Marked, names a file: NotAFolder. (test: `files_contract::disk_obeys_contract`)
- Marked, names a folder: Exists. (test: `files_contract::disk_obeys_contract`)
- Marked, missing: NotFound. (test: `files_contract::disk_obeys_contract`)
- Parent folder missing: NotFound. (test: `files_contract::disk_obeys_contract`)
- Parent is a file: NotAFolder. (test: `files_contract::disk_obeys_contract`)
- Existing file: replaced, Ok. (test: `files_contract::disk_obeys_contract`)

## Disk::append

- append looks with symlink_metadata; opens with O_NOFOLLOW|O_NONBLOCK on unix, FILE_FLAG_OPEN_REPARSE_POINT on Windows, create_new when the file was missing. (test: `files_contract::disk_obeys_contract`)
- It refuses the opened handle if it is a reparse point (Windows), not a regular file, or (unix) its (dev, ino) differs from the look. (test: `opened_append_refusal_tests::opened_append_refusal_cases`)
- A failed write_all can leave a prefix of the bytes in the file.
- Path missing (append): created. (test: `files_contract::disk_obeys_contract`)
- Path is a folder: NotAFile. (test: `files_contract::disk_obeys_contract`)
- Path is a link, dangling included: Link. (test: `files_contract::disk_obeys_contract`)
- Path is a FIFO: NotAFile. (test: `files_contract::disk_obeys_contract`)
- Marked, names a file: NotAFolder. (test: `files_contract::disk_obeys_contract`)
- Marked, names a folder: Exists. (test: `files_contract::disk_obeys_contract`)
- Marked, missing: NotFound. (test: `files_contract::disk_obeys_contract`)
- Parent folder missing: NotFound. (test: `files_contract::disk_obeys_contract`)
- Parent is a file: NotAFolder. (test: `files_contract::disk_obeys_contract`)
- Existing file: bytes added, Ok. (test: `files_contract::disk_obeys_contract`)
- Swapped after the look: Link / Changed (unix) / NotAFile. (test: `opened_append_refusal_tests::opened_append_refusal_cases`)

## Disk::identity

- Identity is (dev, ino) on unix, None on Windows. (test: `files_contract::disk_obeys_contract`)

## Disk::remove_entry

- `notes.txt/` and `notes.txt/.` give `NotAFolder` and leave the file intact. (test: `files_contract::disk_obeys_contract`)
- A folder link with a trailing separator (`sub-link/`, `empty-link/`) gives `NotAFolder` and leaves the link and target intact. (test: `files_contract::disk_obeys_contract`)
- `new/` and `empty/.` give `Ok(())` and remove the empty folder. (test: `files_contract::disk_obeys_contract`)
- Nonempty `sub/` gives `Other` and retains `inner.txt`. (test: `files_contract::disk_obeys_contract`)
- Removing a file link leaves the target’s bytes intact. (test: `files_contract::disk_obeys_contract`)
- Removing a folder link leaves the target and its contents intact. (test: `files_contract::disk_obeys_contract`)
- Removing a file leaves no entry at its path. (test: `files_contract::disk_obeys_contract`)
- Removing an empty folder leaves no entry at its path. (test: `files_contract::disk_obeys_contract`)
- A nonempty folder gives `Other` and retains its file. (test: `files_contract::disk_obeys_contract`)
- A missing entry gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- On Windows removing the junction leaves the target folder and its `sentinel` file intact. (test: `links_windows::hard_link_and_junction_leave_their_targets_intact`)
- On Windows removing the hard link leaves the original file readable as `keep`. (test: `links_windows::hard_link_and_junction_leave_their_targets_intact`)

## SystemClock::default

- The default clock reads a time that never goes backwards. (test: `clock_contract::system_clock_obeys_contract`)

## SystemClock::new

- The clock constructed by `default` advances by at least 20 ms after a 20 ms sleep. (test: `clock_contract::system_clock_obeys_contract`)

## SystemClock::now

- Successive readings never go backwards. (test: `clock_contract::system_clock_obeys_contract`)

## SystemClock::sleep

- Sleeping for 20 ms advances `now` by at least 20 ms. (test: `clock_contract::system_clock_obeys_contract`)
- Sleeping for zero returns without moving `now` backwards. (test: `clock_contract::system_clock_obeys_contract`)

## SystemClock::wall_secs

- The reading exceeds 1,600,000,000 Unix seconds. (test: `clock_contract::system_clock_obeys_contract`)
- The reading does not decrease after a 20 ms sleep. (test: `clock_contract::system_clock_obeys_contract`)
- A system time before the Unix epoch reads as 0. (test: `wall_secs_at_tests::wall_secs_at_clamps_before_epoch`)

## open_in_folder

- Opens a direct file for reading. (test: `files_contract::disk_obeys_contract`)
- Opens a nested file through its parent folders. (test: `files_contract::disk_obeys_contract`)
- A final link gives `Link`. (test: `files_contract::disk_obeys_contract`)
- An intermediate link gives `Link`. (test: `files_contract::disk_obeys_contract`)
- A missing file gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- A path outside the folder gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- A parent component gives `Outside`. (test: `files_contract::disk_obeys_contract`)
- On unix the filesystem root itself gives `NotAFile`. (test: `read_no_follow_unix::the_root_itself_is_not_a_file`)
- On unix a name with an embedded NUL gives `Other`. (test: `read_no_follow_unix::an_embedded_nul_is_refused_not_truncated`)
- A NUL byte in a middle part also gives `Other`. (test: `open_in_folder_tests::nul_in_a_path_part_is_other`)

## checked_path

- An absolute descendant splits into the filesystem root and ordered names. (test: `checked_path_tests::only_plain_descendants`)
- A parent component gives `Outside`. (test: `checked_path_tests::only_plain_descendants`)
- A sibling sharing the folder name prefix gives `Outside`. (test: `checked_path_tests::only_plain_descendants`)
- An unrelated path gives `Outside`. (test: `checked_path_tests::only_plain_descendants`)
- A relative folder gives `Outside`. (test: `checked_path_tests::a_relative_folder_is_outside`)

## OPEN_REPARSE_POINT and BACKUP_SEMANTICS (Windows)

- On Windows, host exports `OPEN_REPARSE_POINT: u32 = 0x0020_0000` at the crate root. `FILE_FLAG_OPEN_REPARSE_POINT` opens the reparse point itself, not its target.
- On Windows, host exports `BACKUP_SEMANTICS: u32 = 0x0200_0000` at the crate root. `FILE_FLAG_BACKUP_SEMANTICS` allows opening a directory.
- Host defines each flag once, in `open_reparse_point.rs` and `backup_semantics.rs` respectively, and uses them for its own Windows opens.
- Neither flag is exported on any other platform.

No test; the Windows compile runs on gammaAI.

## open_entry_itself

- On Windows a regular file opens for reading. (test: `files_contract::disk_obeys_contract`)
- On Windows a WOF-backed file opens as Windows reports it. When Windows shows no reparse tag and no reparse attribute, the file opens through one handle with nothing held, and its contents read back. When Windows reports IO_REPARSE_TAG_WOF, the file is read through a second handle while its reparse handle stays open, and it cannot be deleted until both handles close. When Windows reports IO_REPARSE_TAG_WOF but the external backing cannot be read, the row skips (SKIP WOF). (test: `open_entry_itself_tests::a_wof_backed_file_is_opened_as_windows_reports_it`; the tagged, second-handle branch has not been seen on gammaAI and is owed until it is.)
- On Windows a failure to read the first handle's metadata gives that error. (test: `open_entry_with_tests::open_entry_with_returns_the_metadata_and_reopen_errors`, row "metadata fails"; Windows)
- On Windows a failure to reopen a non-link reparse point for reading gives that error. (test: `open_entry_with_tests::open_entry_with_returns_the_metadata_and_reopen_errors`, row "reopen fails"; Windows)
- A folder can be opened to reach a nested file. (test: `files_contract::disk_obeys_contract`)
- A file link is recognized without following it. (test: `files_contract::disk_obeys_contract`)
- A folder link is recognized without following it. (test: `files_contract::disk_obeys_contract`)
- A missing entry reports a missing path. (test: `files_contract::disk_obeys_contract`)
- On Windows a non-link reparse point is reopened for reading while the first handle stays open: the reparse attribute decides it. (test: `is_reparse_point_tests::is_reparse_point_cases`)

## is_reparse_point

- Zero attributes are not a reparse point. (test: `is_reparse_point_tests::is_reparse_point_cases`)
- The reparse attribute alone is a reparse point. (test: `is_reparse_point_tests::is_reparse_point_cases`)
- A folder with the reparse attribute is a reparse point. (test: `is_reparse_point_tests::is_reparse_point_cases`)
- The folder attribute alone is not a reparse point. (test: `is_reparse_point_tests::is_reparse_point_cases`)
- The archive attribute alone is not a reparse point. (test: `is_reparse_point_tests::is_reparse_point_cases`)
- All bits set are a reparse point. (test: `is_reparse_point_tests::is_reparse_point_cases`)
- All bits except the reparse bit are not a reparse point. (test: `is_reparse_point_tests::is_reparse_point_cases`)

## open_regular

- A regular file opens for a bounded read. (test: `files_contract::disk_obeys_contract`)
- A final link gives `None`; a link in a folder on the way is followed and gives the file's bytes. (test: `files_contract::disk_obeys_contract`)
- A directory gives `None`. (test: `files_contract::disk_obeys_contract`)
- A missing file gives `None`. (test: `files_contract::disk_obeys_contract`)

## open_error

- `ELOOP` gives `Link`. (test: `open_error_tests::maps_no_follow_failures`)
- `ENOTDIR` gives `Link`. (test: `open_error_tests::maps_no_follow_failures`)
- `ENOENT` gives `NotFound`. (test: `open_error_tests::maps_no_follow_failures`)

## file_error

- On unix, `EACCES` from `open`, `stat` or `canonicalize` under a folder that cannot be read maps to `Other`. (test: `files_contract::disk_obeys_contract`)
- `NotFound` stays `NotFound`. (test: `file_error_tests::maps_io_failures`)
- `AlreadyExists` gives `Exists`. (test: `file_error_tests::maps_io_failures`)
- `NotADirectory` gives `NotAFolder`. (test: `file_error_tests::maps_io_failures`)
- `IsADirectory` gives `NotAFile`. (test: `file_error_tests::maps_io_failures`)
- Permission denial gives `Other` with the original message. (test: `file_error_tests::maps_io_failures`)

## is_plain_name

- Accepts `probe.txt`. (test: `is_plain_name_tests::one_complete_name`)
- Accepts `.hidden`. (test: `is_plain_name_tests::one_complete_name`)
- Rejects an empty name. (test: `is_plain_name_tests::one_complete_name`)
- Rejects `.`. (test: `is_plain_name_tests::one_complete_name`)
- Rejects `..`. (test: `is_plain_name_tests::one_complete_name`)
- Rejects `../x`. (test: `is_plain_name_tests::one_complete_name`)
- Rejects `a/b`. (test: `is_plain_name_tests::one_complete_name`)
- Rejects a trailing separator. (test: `is_plain_name_tests::one_complete_name`)
- Rejects `/x`. (test: `is_plain_name_tests::one_complete_name`)
- Rejects `./x`. (test: `is_plain_name_tests::one_complete_name`)

## temp_name

- Without an extension the name ends in the process ID and counter, starting at zero. (test: `temp_name_tests::names_stay_in_the_temp_folder`)
- With an extension the name ends in the counter and dotted extension. (test: `temp_name_tests::names_stay_in_the_temp_folder`)
- A separator in the stem gives `Outside`. (test: `temp_name_tests::names_stay_in_the_temp_folder`)
- A separator in the extension gives `Outside`. (test: `temp_name_tests::names_stay_in_the_temp_folder`)

## create_temp

- Repeated directory requests produce distinct empty-folder names with the requested prefix. (test: `files_contract::disk_obeys_contract`)
- Repeated file requests produce distinct paths with the requested prefix and extension. (test: `files_contract::disk_obeys_contract`)
- A taken name is retried under a different name starting with `cctao-probe-` in the temporary folder. (test: `create_temp_tests::create_temp_cases`)
- Permission denial gives `Other` with the original message after one try. (test: `create_temp_tests::create_temp_cases`)

## TempEntry::create

- A taken name reports a collision so the caller can try another name. (test: `temp_collision::a_taken_temp_name_is_skipped_on_disk`)

## TempFolder::create

- Creates an empty folder at the requested path. (test: `files_contract::disk_obeys_contract`)

## TempFile::create

- Creates a new file containing the supplied bytes. (test: `files_contract::disk_obeys_contract`)

## write_new

- `write_new(path, bytes, mode)` takes `mode: Option<u32>` and creates a new file containing the supplied bytes. (test: `files_contract::disk_obeys_contract`)
- An existing path gives `Exists`. (test: `files_contract::disk_obeys_contract`)
- A refused overwrite leaves the old bytes intact. (test: `files_contract::disk_obeys_contract`)
- A failed write means closing the partly written file, trying to remove it and returning the write error. (test: `must_remove_tests::must_remove_cases`)

## write_new_through

- The writer and mode setter are parameters. On unix with `Some(m)`, the setter applies `0o600` through the new file's handle before the writer runs and exactly `m` after it finishes. With `None` or off unix, only the writer runs. (test: `write_new_through_tests::write_new_through_orders_operations_and_cleans_up_failures`)
- If the writer or either mode set fails, the call closes and removes the file it made and returns the error. It never removes an existing file. (test: `write_new_through_tests::write_new_through_orders_operations_and_cleans_up_failures`)

## must_remove

- A successful write keeps the file. (test: `must_remove_tests::must_remove_cases`)
- `WriteZero` calls for removal. (test: `must_remove_tests::must_remove_cases`)
- `Other` calls for removal. (test: `must_remove_tests::must_remove_cases`)

## Choices

Chose: Unix uses libc 0.2.191, the version already locked for engines, for handle-relative no-follow opens.

Chose: SystemClock owns its starting Instant, so now measures time since construction.

Chose: Both temporary makers validate the complete generated name before joining it to the temporary folder. A separator that would introduce a path component gives Outside. (test: `temp_name_tests::names_stay_in_the_temp_folder`)
