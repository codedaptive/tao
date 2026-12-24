# 0090. On Windows a home file swapped for a regular file is not caught

- Date: 2026-12-23
- Decided by: the designer while Bob was away, on Coord-cli's question (#14084) about Kong's fix-forward
  vnopvoutxvxkswsvxkyttuomxmopvmsl#4 (`crates/cli/src/home_files/same_file.rs:16`).
- Spec change: SPEC-cli WO-cli-5, under "A link on Windows is any reparse point", gains "What is left". On unix the
  handle opened after the look must be the file looked at, with the same device and inode. On Windows, stable std
  gives no file identity, so the opened handle is refused only when it is a reparse point or not a regular file. A
  regular file swapped in between the look and the open is not caught, and that is a stated limit.

## What changes
- No code changes. `same_file` compares device and inode on unix and nothing off unix, and
  `install/disk/read_record_text.rs` does the same for the install record. `same_file_windows_tests` pins the
  Windows behaviour. The spec now says what the code does.

## Why
- **The window gives nobody anything.** The files are the ones WO-cli-5 checks, such as the savings log, the
  telemetry files, the session keys and the install record, all under the user's own home folder. Whoever can swap one of them for another
  regular file between the look and the open can also write that file directly. WO-cli-4's "What is left"
  (ADR 0020) gives the same reason for the state folder's folders, where stable std on Windows gives no folder
  identity either.
- **What the checks are for still holds on Windows.** A link, a junction or any other reparse point that a person
  or a tool made is refused at the look and again on the opened handle.

## Not chosen
- **A real Windows identity compare** (volume serial number and file index). std's `volume_serial_number` and
  `file_index` are unstable, so this would need a new system call behind host, the implementation crate. That
  adds code and a dependency to close a window that, as above, protects nothing.
