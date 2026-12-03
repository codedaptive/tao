# 0020. The state folder's folders are looked at again at each use

- Date: 2026-12-02
- Decided by: the designer, on Nagatha's security finding msqsnnxp#1 (sev 3), which Kong had raised before
  publish, and on Coord-cli's pick (#5325). Bob is away; this is for his review.
- Spec change: `SPEC-cli.md` WO-cli-4 gains two sub-bullets under "The state folder's folders are looked at first",
  "And again at each use" and "What is left", and a line in its Tests.

## Why
- **The walk looked once.** Install and uninstall looked at `.local`, `.local/state` and `.local/state/cctao` before
  reading the record. After that, the record read, `make_dirs`, the record write and uninstall's removals went by
  path. A folder swapped for a link after the walk would send them through it. `read_record_text` checks the record
  file at the look and on its handle, but not the folders above it.
- **Looking again at each use is what std allows.** On unix, the device and inode kept from the first look show
  whether the folder at a later look is the same one. This is the same test `read_record_text` makes on the record
  file. On Windows stable std gives no file identity, so a later look repeats the walk's three tests. cli writes
  files with std alone (WO-cli-4).
- **Each refusal keeps the `next:` line of the step where it happens.** So the user is never told that nothing was
  placed after something was, or sent to a `cctao uninstall` that is gone.

## What is left, and why it is accepted
- A folder swapped and swapped back between two looks is not caught. Closing that needs every open, `mkdir` and
  removal made relative to an opened folder (`openat` and its kin on unix, a handle-relative open on Windows). std
  gives neither.
- The window gives nobody anything they could not already do. Swapping one of these folders takes write access to
  the folder above it. With that access, a person can put a folder and a record of their own there, with no link at
  all. The walk and the later looks pass that record, and uninstall removes what it names. What the looks keep out
  is a link that a person or a tool made, such as a dotfiles manager, whether it was there at the start or put
  there while cctao ran.

## Held for Bob
- Binding every access to the folders looked at would need a new dependency in cli on unix (`rustix`, or `libc`'s
  `openat`), and hand-written Windows calls. It is held as a `next review tao` question. The designer recommends
  against it, for the reason above.

## Not chosen
- **Looking only once, as before.** A swap at any time after the walk went uncaught, where one more look per step
  costs three `symlink_metadata` calls.
- **The same later looks for the savings log, the telemetry files and the session keys** (WO-cli-5). A swap there
  misplaces one line and removes nothing. The access needed to swap a folder there is the access to write those
  files.
