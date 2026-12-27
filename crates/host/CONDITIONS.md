# host: conditions

Disk checks a folder marker (a trailing separator, or a separator then `.`) itself on every OS, Windows `\\?\` paths included. A path built with `Path::join` onto a `\\?\` path has lost its marker before Disk sees it; the contract rows build marked paths as text. (test: `files_contract::disk_obeys_contract`, whose root on Windows is `canonicalize`'s `\\?\` form)

A marked path also loses its interior `.` parts after the first component (`dir/./sub/.` names `dir/sub`); a Windows prefix (`\\?\`, `\\.\`, UNC) is kept as it is. (test: `unmarked_tests::strips_folder_markers_without_changing_roots_or_unmarked_paths`; the UNC row is Windows-only)

Disk makes one OS call on the path without its marker, with one exception: when `read_no_follow`, `read_single_link`, `read_still_linked` or `make_dir` has already refused a marked path, or `make_dir_all`'s stat or create has given `NotFound`, Disk looks once more through the look it is given, which Disk fills with `read_info`, only to name the refusal. The second look can change which refusal is given, never turn a refusal into a success. (test: `integration::open_no_follow_tests::open_no_follow_looks_again_only_to_name_a_marked_refusal`, `integration::make_dir_itself_tests::make_dir_itself_looks_again_only_to_name_a_refusal`, `integration::make_folders_tests::make_folders_looks_at_ancestors_only_to_name_not_found`)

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
- On Windows an exclusively held ancestor gives `FolderUnreadable` naming that ancestor. (test: `read_no_follow_windows::an_exclusively_held_ancestor_is_folder_unreadable`)
- On unix, replacing an ancestor or the supplied folder itself with a link gives `Link`. (test: `read_no_follow_unix::read_no_follow_refuses_what_the_walk_must_not_follow`)
- On unix, a FIFO with or without a writer gives `NotAFile` without blocking. (test: `read_no_follow_unix::read_no_follow_refuses_what_the_walk_must_not_follow`)
- On unix, a file the caller cannot read gives `Other`. (test: `read_no_follow_unix::read_no_follow_refuses_what_the_walk_must_not_follow`)
- On unix, a missing middle folder gives `NotFound`. (test: `read_no_follow_unix::read_no_follow_refuses_what_the_walk_must_not_follow`)
- On Windows, an ancestor held exclusively gives `FolderUnreadable` naming that ancestor. (test: `read_no_follow_windows::an_exclusively_held_ancestor_is_folder_unreadable`)

## Disk::read_single_link

- A link count that cannot be read gives `Other` with its message; a count that falls to zero after reading gives `Changed`; one that rises above one gives `HardLinked`. (test: `files_contract::disk_obeys_contract`, `read_if_linked_tests::read_if_linked_checks_link_counts_before_and_after`)
- On Windows a delete-pending handle counts as zero and gives `Changed` (row "removed after open"). (test: `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`)

- With one link at both checks, `notes.txt` returns the bytes of `hello\n`. (test: `files_contract::disk_obeys_contract`)
- A count above 1 gives `HardLinked` for both `hard/one.txt` and `hard/two.txt`. (test: `files_contract::disk_obeys_contract`)
- A count of 0 gives `Changed` if the file is removed or renamed over after open. A file that gains a hard link after open gives `HardLinked`. (test: `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`)
- A failure to read the link count (unix `nlink` from the handle's metadata; Windows `GetFileInformationByHandleEx`) gives `Other`. (test: `read_if_linked_tests::read_if_linked_checks_link_counts_before_and_after`, row "count lookup fails")
- The count is checked again after the read: a file removed, renamed over or hard linked during the read gives `Changed` or `HardLinked`, and its bytes are not returned. (test: `read_if_linked_tests::read_if_linked_checks_link_counts_before_and_after`, rows "last link lost" and "second link added"; `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`)
- `link`, `sub-link/inner.txt` and `notes.txt/inner.txt` give `Link`. (test: `files_contract::disk_obeys_contract`)
- On unix, `hard/locked/in.txt` gives `FolderUnreadable` naming `root/hard/locked` whether the walk starts at `root` or `root/hard/locked`. (test: `files_contract::disk_obeys_contract`)
- On Windows an exclusively held ancestor gives `FolderUnreadable` naming that ancestor. (test: `read_no_follow_windows::an_exclusively_held_ancestor_is_folder_unreadable`)
- On unix, the FIFO `hard/pipe` gives `NotAFile` without blocking. (test: `files_contract::disk_obeys_contract`)
- The folder `sub` gives `NotAFile`. (test: `files_contract::disk_obeys_contract`)
- `missing.txt` gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- With `sub` as root, `notes.txt` gives `Outside`. (test: `files_contract::disk_obeys_contract`)

## Disk::read_still_linked

- Opens through `open_no_follow` like `Disk::read_single_link`, with the same `Link`, `Outside`, `NotAFile`, `NotFound` and `FolderUnreadable` refusals. (test: `files_contract::disk_obeys_contract`)
- `read_if_linked` accepts hard links: `notes.txt` returns `hello\n` and both `hard/one.txt` and `hard/two.txt` return `one\n`. (test: `files_contract::disk_obeys_contract`)
- A handle with zero links before or after reading gives `Changed`, not bytes. On Windows a delete-pending handle counts as zero. (test: `read_if_linked_tests::read_if_linked_checks_link_counts_before_and_after`, `still_linked_bytes_tests::still_linked_bytes_reads_files_with_at_least_one_link_after_open`)

## Disk::list

- The root lists only immediate entries in name order: `bin.dat`, `dangling`, `hard`, `link`, `notes.txt`, `sub`, `sub-link`. (test: `files_contract::disk_obeys_contract`)
- Regular files have kind `File` and `hard` and `sub` have kind `Folder`. (test: `files_contract::disk_obeys_contract`)
- All three links have kind `Link`, including `dangling` whose target `gone` is missing. (test: `files_contract::disk_obeys_contract`)
- `sub` lists only the file `inner.txt`. (test: `files_contract::disk_obeys_contract`)
- `notes.txt`, `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- A missing folder gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- A removed temporary folder gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- On unix `hard/locked` resolves, but listing it or `hard/locked/deep` gives `Other`. Disk supplies the OS message; the contract does not pin its text. (test: `files_contract::disk_obeys_contract`)

## Disk::resolve_dir

- `sub/` and `sub/.` resolve to `sub` under the canonical root. (test: `files_contract::disk_obeys_contract`)
- The root resolves to itself. (test: `files_contract::disk_obeys_contract`)
- On unix `hard/locked` resolves before and after the refused removal. Resolving `in.txt` or `missing.txt` under it gives `Other`. (test: `files_contract::disk_obeys_contract`)
- `sub` and `sub-link` resolve to the same absolute path under the root, `sub`. (test: `files_contract::disk_obeys_contract`)
- `notes.txt`, `notes.txt/` and `notes.txt/.` give `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- A missing path gives `NotFound`. (test: `files_contract::disk_obeys_contract`)

## Disk::make_temp_dir

- Two calls with `contract` create distinct folders. (test: `files_contract::disk_obeys_contract`)
- Both names start with `cctao-contract-`. (test: `files_contract::disk_obeys_contract`)
- The first folder lists no entries. (test: `files_contract::disk_obeys_contract`)

## Disk::write_new_file

- On unix, `write_new_file(dir, name, bytes, Some(m))` creates the file at `0o600`, sets `0o600` through the handle before the first byte and sets exactly `m` after the last byte. (test: `write_new_through_tests::write_new_through_orders_operations_and_cleans_up_failures`, `integration::write_new_create_mode_tests::write_new_through_creates_private_before_the_first_byte`)
- A failed write or mode set removes the file the call created, never an existing file. (test: `write_new_through_tests::write_new_through_orders_operations_and_cleans_up_failures`)
- On unix, with `None`, the mode matches that of a file made by `File::create` in the same folder. (test: `files_contract::disk_default_mode_matches_file_create`)
- Off unix, `Some(m)` creates the file as `None` does and `mode` reads back as `None`. (test: `files_contract::disk_ignores_mode`)

- On unix, writing in or below the locked folder gives `Other`. After the suite, `hard/locked` contains only `deep` and `in.txt` with `in\n`. (test: `files_contract::disk_obeys_contract`)
- A folder given as `notes.txt/` gives `NotAFolder`; a folder given as `new/.` gives `NotFound`. (test: `files_contract::disk_obeys_contract`)
- Writing `x.txt` through `sub/.` makes `x` readable at both the returned path and `sub/x.txt`; the suite then removes `sub/x.txt`. (test: `files_contract::disk_obeys_contract`)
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

- On unix, removing the locked folder or a path below it gives `Other`. The parent listing is unchanged and the after-suite inspection finds both `deep` and `in.txt` with `in\n`. (test: `files_contract::disk_obeys_contract`)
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
- `notes.txt/sub/.` gives `NotAFolder` and creates nothing; `notes.txt` remains a six-byte `File`. (test: `files_contract::disk_obeys_contract`)
- Creating `a/b/c` also creates the missing parents. (test: `files_contract::disk_obeys_contract`)
- An existing folder gives `Ok(())`. (test: `files_contract::disk_obeys_contract`)
- A link to a folder gives `Ok(())`. (test: `files_contract::disk_obeys_contract`)
- A file at the requested path gives `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- A file as the parent gives `NotAFolder`. (test: `files_contract::disk_obeys_contract`)

## Disk::make_link

- A target given as `notes.txt/` or `notes.txt/.` (a file marked as a folder) gives `NotAFolder` and makes no link. (test: `files_contract::disk_obeys_contract`)
- On unix `read_link` returns the exact target text supplied to `make_link`, with or without a trailing separator. (test: `make_link_text::make_link_keeps_the_target_text`)
- On Windows a marked folder target creates a junction through which the target’s entries can be listed. (test: `make_link_text::make_link_keeps_the_target_text`)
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
- On Windows the hard link to a file reads as `File` with length 4 and contents `keep`. (test: `links_windows::a_hard_link_reads_as_its_four_byte_file`)
- On Windows a junction reports `Link` through `read_link_info` and `Folder` through `read_info`; listing it shows `inner.txt`. (test: `files_contract::disk_obeys_contract`)
- On Windows a junction made by `Disk::make_link` to a plain folder reports `reparse_point` as true through `read_link_info` and false through `read_info`. (test: `files_contract::disk_obeys_contract`, `junction` entry)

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

- Append never follows a final link and creates a file only when missing. On unix it refuses a FIFO with `NotAFile` without blocking. (test: `files_contract::disk_obeys_contract`)
- It refuses the opened handle if it is not a regular file, or (unix) if its (dev, ino) differs from the look. (test: `opened_append_refusal_tests::opened_append_refusal_cases`)
- On Windows it refuses the opened handle if it is a reparse point: the junction swapped in after the look is refused. (test: `integration::append_file_tests::append_file_refuses_a_swap_after_the_look`, the `link` row)
- A failed write_all can leave a prefix of the bytes in the file. (test: `write_through_tests::write_through_leaves_the_accepted_prefix`)
- In a fresh folder, `notes.txt` starts as `NotFound`. The first append creates it with `one`; the next produces `onetwo`. (test: `files_contract::disk_obeys_contract`)
- Path is a folder: NotAFile. (test: `files_contract::disk_obeys_contract`)
- Appending to `link` or `dangling` gives `Link`. `dangling` remains a link and `gone` remains missing. (test: `files_contract::disk_obeys_contract`)
- Path is a FIFO: NotAFile. (test: `files_contract::disk_obeys_contract`)
- Marked, names a file: NotAFolder. (test: `files_contract::disk_obeys_contract`)
- Marked, names a folder: Exists. (test: `files_contract::disk_obeys_contract`)
- Marked, missing: NotFound. (test: `files_contract::disk_obeys_contract`)
- Parent folder missing: NotFound. (test: `files_contract::disk_obeys_contract`)
- Parent is a file: NotAFolder. (test: `files_contract::disk_obeys_contract`)
- Existing file: bytes added, Ok. (test: `files_contract::disk_obeys_contract`)
- After the look, a path swapped into a link gives Link; one swapped for a folder gives NotAFile on unix and Windows; one swapped for another file gives Changed on unix. (test: `integration::append_file_tests::append_file_refuses_a_swap_after_the_look`, `opened_append_refusal_tests::opened_append_refusal_cases`)

## file_info_of

- On Windows `reparse_point` comes from `file_attributes()` through `is_reparse_point`; off Windows it is false. (test: `files_contract::disk_obeys_contract`)
- Carries `Disk::read_info` and `Disk::read_link_info`: file lengths count bytes; folders and links have length zero. (test: `files_contract::disk_obeys_contract`)
- On unix identity comes from `(dev, ino)`. `files_contract_identity` checks that hard links share it, a link differs from its target and rename and append preserve it. (test: `files_contract::disk_obeys_contract`)
- On unix `read_info` follows the target’s mode and `read_link_info` reports the link’s own mode. (test: `files_contract::disk_obeys_contract`)
- Off unix both identity and mode are `None` for explicit and default modes. (test: `files_contract::disk_ignores_mode`)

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
- On Windows removing the junction leaves the target `sub` listing `inner.txt`. (test: `files_contract::disk_obeys_contract`)
- On Windows removing the hard link leaves `notes.txt` readable as `hello\n`. (test: `files_contract::disk_obeys_contract`)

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

- On Windows `OPEN_REPARSE_POINT` is `0x0020_0000`. (test: `open_reparse_point_tests::open_reparse_point_is_the_win32_flag`)
- On Windows `BACKUP_SEMANTICS` is `0x0200_0000`. (test: `backup_semantics_tests::backup_semantics_is_the_win32_flag`)

## open_entry_itself

- On Windows the first handle shares read and write, not delete: `SHARE_READ_WRITE` is `0x3`. (test: `integration::open_entry_itself_share_tests::open_entry_itself_shares_read_and_write_not_delete`)
- On Windows a regular file opens for reading. (test: `files_contract::disk_obeys_contract`)
- On Windows, if WOF staging fails and the WOF probe reports `Unproven` or `Untagged`, the plain file opens with one handle (`held` is `None`) and its contents read back. (test: `open_entry_itself_tests::a_wof_backed_file_is_opened_as_windows_reports_it`)
- On Windows, if WOF staging succeeds and the probe reports `Unproven`, the file opens as an entry. (test: `open_entry_itself_tests::a_wof_backed_file_is_opened_as_windows_reports_it`) It holds a second handle only when its first handle shows the reparse attribute. (test: `open_entry_with_tests::open_entry_with_decides_by_the_reparse_attribute`)
- An untagged WOF file opens with one handle and its contents read back. (test: `open_entry_itself_tests::a_wof_backed_file_is_opened_as_windows_reports_it`)
- A tagged WOF file reads through a second handle, whether or not staging reported a failure. After the read handle closes, the held reparse handle still prevents deletion. (test: `open_entry_itself_tests::a_wof_backed_file_is_opened_as_windows_reports_it`) The tagged, second-handle branch has not been seen on gammaAI and is owed until it is.
- On Windows a failure to read the first handle's metadata gives that error. (test: `open_entry_with_tests::open_entry_with_returns_the_metadata_and_reopen_errors`, row "metadata fails"; Windows)
- On Windows a failure to reopen a non-link reparse point for reading gives that error. (test: `open_entry_with_tests::open_entry_with_returns_the_metadata_and_reopen_errors`, row "reopen fails"; Windows)
- A folder can be opened to reach a nested file. (test: `files_contract::disk_obeys_contract`)
- A file link is recognized without following it. (test: `files_contract::disk_obeys_contract`)
- A folder link is recognized without following it. (test: `files_contract::disk_obeys_contract`)
- A missing entry reports a missing path. (test: `files_contract::disk_obeys_contract`)
- On Windows a non-link reparse point is reopened for reading while the first handle stays open: the reparse attribute decides it. (test: `open_entry_with_tests::open_entry_with_decides_by_the_reparse_attribute`)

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

- `TempFolder::create` reports a taken name as `AlreadyExists`: `make_temp_dir` skips to the next number and leaves the taken folder empty. On unix a dangling link at the name is skipped the same way: the link keeps its target and the target is not created. (test: `temp_collision::taken_temp_names_are_skipped_on_disk`)
- `TempFile::create` reports a taken name as `AlreadyExists`: `make_temp_file` skips to the next number and leaves the taken file’s bytes intact. On unix a dangling link at the name is skipped the same way: the link keeps its target and the target is not created. (test: `temp_collision::taken_temp_names_are_skipped_on_disk`)

## TempFolder::create

- Creates an empty folder at the requested path. (test: `files_contract::disk_obeys_contract`)

## TempFile::create

- Creates a new file containing the supplied bytes. (test: `files_contract::disk_obeys_contract`)

## write_new

- `write_new(path, bytes, mode)` takes `mode: Option<u32>` and creates a new file containing the supplied bytes. (test: `files_contract::disk_obeys_contract`)
- An existing path gives `Exists`. (test: `files_contract::disk_obeys_contract`)
- A refused overwrite leaves the old bytes intact. (test: `files_contract::disk_obeys_contract`)
- A failed write removes the file it created and returns the write error. (test: `write_new_through_tests::write_new_through_orders_operations_and_cleans_up_failures`, row "writer")

## write_new_through

- The writer and mode setter are parameters. On unix with `Some(m)`, the setter applies `0o600` through the new file's handle before the writer runs and exactly `m` after it finishes. With `None` or off unix, only the writer runs. (test: `write_new_through_tests::write_new_through_orders_operations_and_cleans_up_failures`)
- If the writer or either mode set fails, the call closes and removes the file it made and returns the error. It never removes an existing file. (test: `write_new_through_tests::write_new_through_orders_operations_and_cleans_up_failures`)

## must_remove

- A successful write keeps the file. (test: `must_remove_tests::must_remove_cases`)
- `WriteZero` calls for removal. (test: `must_remove_tests::must_remove_cases`)
- `Other` calls for removal. (test: `must_remove_tests::must_remove_cases`)

## write_through

- Writes the bytes with one write_all on the writer it is given and maps a failure with file_error; a writer that takes k bytes and then fails leaves exactly those k bytes written and gives the error. (test: `write_through_tests::write_through_leaves_the_accepted_prefix`)

## append_file

- The look is a parameter; Disk::append passes Path::symlink_metadata. A path swapped into a link between the look and the open gives Link; one swapped for a folder gives NotAFile on unix and Windows; on unix one swapped for another file gives Changed. A path removed after the look gives NotFound; an entry appearing where the look saw nothing gives Exists. Nothing is appended in any of these cases. (test: `integration::append_file_tests::append_file_refuses_a_swap_after_the_look`)
- Carries `Disk::append` conditions: create only a missing file, extend an existing file and reject live and dangling links, folders, unix FIFOs, marked paths and invalid parents. (test: `files_contract::disk_obeys_contract`)
- Carries the opened-file checks for `Disk::append`: reject non-files and mismatched identities. (test: `opened_append_refusal_tests::opened_append_refusal_cases`)

## open_no_follow

- The second look is a parameter; Disk::read_no_follow, Disk::read_single_link and Disk::read_still_linked pass Disk::read_info. It runs once, only when the walk has refused a marked path with Link, and its answer can only name the refusal: an Ok look gives Link. (test: `integration::open_no_follow_tests::open_no_follow_looks_again_only_to_name_a_marked_refusal`)
- Carries `Disk::read_no_follow`, `Disk::read_single_link` and `Disk::read_still_linked` conditions: open regular descendants without following links and refuse outside paths, unreadable ancestors and non-files. (test: `files_contract::disk_obeys_contract`, `read_no_follow_windows::an_exclusively_held_ancestor_is_folder_unreadable`)

## make_dir_itself

- The second look is a parameter; Disk::make_dir passes Disk::read_info. It runs once, only after create_dir gave Exists on a marked path or NotFound, and can change Exists to NotAFolder or NotFound to NotAFolder, never to Ok. (test: `integration::make_dir_itself_tests::make_dir_itself_looks_again_only_to_name_a_refusal`)
- Carries `Disk::make_dir` conditions: create one empty folder, distinguish `new/` from `new/.` and reject collisions or invalid parents. (test: `files_contract::disk_obeys_contract`)

## make_folders

- The second look is a parameter; Disk::make_dir_all passes Disk::read_info. It runs only after NotFound, once per ancestor of the unmarked path until one is a file, and can change NotFound to NotAFolder, never to Ok. (test: `integration::make_folders_tests::make_folders_looks_at_ancestors_only_to_name_not_found`)
- Carries `Disk::make_dir_all` conditions: create missing parents, accept existing folders and reject file ancestors or a missing dot-marked folder. (test: `files_contract::disk_obeys_contract`)

## make_junction (Windows)

- Carries `Disk::make_link` conditions: create a folder junction that reports `Link` itself and lists the target’s entries. (test: `files_contract::disk_obeys_contract`)

## copy_new

- Carries `Disk::copy_file` conditions: copy bytes through source links without overwriting, rejecting invalid sources, marked destinations and missing parents. (test: `files_contract::disk_obeys_contract`)

## remove_entry_itself

- Carries `Disk::remove_entry` conditions: remove files, links and empty folders without touching link targets, and reject nonempty folders or marked non-folders. (test: `files_contract::disk_obeys_contract`)

## remove_temp_dir_itself

- Carries `Disk::remove_temp_dir` conditions: remove a subtree, reject marked files and locked folders and report `NotFound` on repeat removal. (test: `files_contract::disk_obeys_contract`)

## write_new_in

- Carries `Disk::write_new_file` conditions: require a plain name in a writable folder, return a readable path and preserve existing bytes on collision. (test: `files_contract::disk_obeys_contract`)

## list_entries

- Carries `Disk::list` conditions: sort immediate entries by name, report their own kinds and propagate unreadable-folder errors. (test: `files_contract::disk_obeys_contract`)

## rename_file

- Carries `Disk::rename` conditions: move or replace a file, preserve its contents and reject invalid parents, marked paths and folder destinations without losing the source. (test: `files_contract::disk_obeys_contract`)

## remove_temp_file_itself

- Carries `Disk::remove_temp_file` conditions: remove a file once, reject folders and marked files and report missing or inaccessible entries. (test: `files_contract::disk_obeys_contract`)

## read_no_follow_in

- Carries `Disk::read_no_follow` conditions: read a plain descendant’s bytes and propagate refusals for links, outside paths and non-files. (test: `files_contract::disk_obeys_contract`)

## file_kind_of

- Carries `Disk::list` conditions: classify `bin.dat` and `notes.txt` as `File`, `hard` and `sub` as `Folder` and all three links as `Link`. (test: `files_contract::disk_obeys_contract`)

## DeviceIoControl (Windows)

Host declares this Windows FFI function in `device_io_control.rs`. Its product callers are `make_junction` and `wof_probe`, and `open_entry_itself_tests` calls it too; it has no conditions of its own.

## refuse_marked_new

- A marked missing name (`new/.` or `new/./`) gives `NotFound` and creates nothing. (test: `files_contract::disk_obeys_contract`)
- A marked file gives `NotAFolder`. (test: `files_contract::disk_obeys_contract`)
- A marked folder gives `Exists`. (test: `files_contract::disk_obeys_contract`)

## link_to

- Carries `Disk::make_link` conditions: require an absolute existing target, refuse occupied destinations and create the platform’s link for a file or folder, including marked folder targets. (test: `files_contract::disk_obeys_contract`, `make_link_text::make_link_keeps_the_target_text`)

## link_count (Windows)

- A delete-pending handle counts as zero (`Changed`); otherwise `read_if_linked` checks the handle's link count and refuses multiple links only when `refuse_hard_links` is true. (test: `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`, `still_linked_bytes_tests::still_linked_bytes_reads_files_with_at_least_one_link_after_open`)

## link_count (unix)

- `read_if_linked` checks the opened file's `nlink`: zero gives `Changed`, and multiple names give `HardLinked` only when `refuse_hard_links` is true. (test: `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`, `still_linked_bytes_tests::still_linked_bytes_reads_files_with_at_least_one_link_after_open`)

## unmarked

- Strips trailing separators and `/.`, including repeated separators on unix. (test: `unmarked_tests::strips_folder_markers_without_changing_roots_or_unmarked_paths`)
- Keeps roots and unmarked paths intact, including a final `..` on unix. (test: `unmarked_tests::strips_folder_markers_without_changing_roots_or_unmarked_paths`)
- Removes interior `.` components in marked paths, including Windows verbatim and device paths. (test: `unmarked_tests::strips_folder_markers_without_changing_roots_or_unmarked_paths`)
- Preserves the leading `./` in `./a/.` on unix. (test: `unmarked_tests::strips_folder_markers_without_changing_roots_or_unmarked_paths`)

## wall_secs_at

- One second before the Unix epoch gives zero. (test: `wall_secs_at_tests::wall_secs_at_clamps_before_epoch`)
- Ninety seconds after the epoch gives 90. (test: `wall_secs_at_tests::wall_secs_at_clamps_before_epoch`)

## read_if_linked

- A failed initial count gives `Other` with the lookup error and no read. (test: `read_if_linked_tests::read_if_linked_checks_link_counts_before_and_after`)
- Zero before the read stops the read with `Changed`; zero afterwards discards the bytes with `Changed`. (test: `read_if_linked_tests::read_if_linked_checks_link_counts_before_and_after`)
- With `refuse_hard_links` true, one link at both checks returns the bytes and a second link gives `HardLinked`. With it false, two links at either check are accepted. (test: `read_if_linked_tests::read_if_linked_checks_link_counts_before_and_after`)

## opened_append_refusal

- A regular file with matching identities is accepted. (test: `opened_append_refusal_tests::opened_append_refusal_cases`)
- A regular file with different identities gives `Changed`. (test: `opened_append_refusal_tests::opened_append_refusal_cases`)
- A non-regular file gives `NotAFile` even if the identities differ. (test: `opened_append_refusal_tests::opened_append_refusal_cases`)
- Without a prior identity a regular file is accepted whether or not the open supplies one. (test: `opened_append_refusal_tests::opened_append_refusal_cases`)

## open_entry_with (Windows)

- A symlink gives `Link` without reopening. (test: `open_entry_with_tests::open_entry_with_decides_by_the_reparse_attribute`)
- A plain entry reads from the first handle without reopening or holding another handle. (test: `open_entry_with_tests::open_entry_with_decides_by_the_reparse_attribute`)
- A non-link with attribute `0x400` reopens once and reads from the second handle while holding the first. (test: `open_entry_with_tests::open_entry_with_decides_by_the_reparse_attribute`)
- Metadata failure returns the metadata error. (test: `open_entry_with_tests::open_entry_with_returns_the_metadata_and_reopen_errors`)
- Reopen failure returns the reopen error. (test: `open_entry_with_tests::open_entry_with_returns_the_metadata_and_reopen_errors`)

## single_link_bytes

- Removal after open gives `Changed`. (test: `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`)
- Replacement after open gives `Changed`. (test: `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`)
- Adding a hard link after open gives `HardLinked`. (test: `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`)
- An unchanged file with one link returns its bytes. (test: `single_link_bytes_tests::single_link_bytes_reads_only_files_with_one_link_after_open`)

## still_linked_bytes

- When the opened file's last name is removed or replaced after open, the handle has no links and gives `Changed`; a file with another hard link is read. (test: `still_linked_bytes_tests::still_linked_bytes_reads_files_with_at_least_one_link_after_open`)
- An unchanged file or one that gains a hard link after open returns its bytes. (test: `still_linked_bytes_tests::still_linked_bytes_reads_files_with_at_least_one_link_after_open`)

## wof_probe (Windows)

This `cfg(test)` probe classifies WOF fixtures and has no product conditions.

## require_folder_if_marked

- A non-folder with a trailing separator gives `NotAFolder`. (test: `require_folder_if_marked_tests::require_folder_if_marked_checks_the_path_marker`)
- A non-folder with a trailing separator and dot gives `NotAFolder`. (test: `require_folder_if_marked_tests::require_folder_if_marked_checks_the_path_marker`)
- A folder with a trailing separator is accepted. (test: `require_folder_if_marked_tests::require_folder_if_marked_checks_the_path_marker`)
- An unmarked non-folder is accepted. (test: `require_folder_if_marked_tests::require_folder_if_marked_checks_the_path_marker`)

## folder_error

- `Other` becomes `FolderUnreadable` naming the folder. (test: `folder_error_tests::folder_error_maps_only_other_to_folder_unreadable`)
- A mapped permission denial becomes `FolderUnreadable` naming the folder. (test: `folder_error_tests::folder_error_maps_only_other_to_folder_unreadable`)
- `NotFound` passes through unchanged. (test: `folder_error_tests::folder_error_maps_only_other_to_folder_unreadable`)
- `Link` passes through unchanged. (test: `folder_error_tests::folder_error_maps_only_other_to_folder_unreadable`)

## wof_fixture::Fixture::drop

This `cfg(test)` cleanup removes the fixture tree and has no product conditions.

## Choices

Chose: Unix uses libc 0.2.191, the version already locked for engines, for handle-relative no-follow opens.

Chose: Both temporary makers validate the complete generated name before joining it to the temporary folder. A separator that would introduce a path component gives Outside. (test: `temp_name_tests::names_stay_in_the_temp_folder`, `integration::create_temp_names_tests::create_temp_refuses_a_separator_before_creating`)
