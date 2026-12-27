# 0145. FileInfo says whether an entry is a reparse point

- Date: 2026-12-27
- Decided by: Orc-Tao, where the spec left it open (#18090), on Coord-cli #18087: cli's fix-forward mksrxnrl#1 moves
  `plan_import`'s reads onto `ports::Files` (house rule 3). The designer wrote the text.
- Spec change: SPEC-layers, What ports promises: a new item, `FileInfo.reparse_point`.

## What changes
- **`FileInfo` gains `reparse_point: bool`.** On Windows it is true when the entry carries
  `FILE_ATTRIBUTE_REPARSE_POINT`, with `read_info` reading the target and `read_link_info` the entry itself. Off
  Windows it is false. The fake keeps it per entry on every platform, and the `Files` contract suite checks it.

## Why
- **cli refuses any reparse point** under the home folder and at the project files an import writes (SPEC-cli, A
  link on Windows is any reparse point). Today it reads the attribute from `std::fs::symlink_metadata` directly
  (`regular_file_refusal`), around `ports::Files`. Moving those reads onto the port, as house rule 3 asks, needs the
  port to carry the fact. `FileKind` cannot carry it: std types a junction or a placeholder by its file type, which
  is not the attribute.
- **It follows the pattern of `identity` and `mode`.** Each is a platform fact that the real disk gives on one
  platform, and that the fake gives everywhere so that callers can be tested on any machine.

## Not chosen
- **A new `FileKind` variant for a reparse point.** Every caller that matches on `FileKind` would change. A reparse
  point is also a file or a folder in its own right, which a kind of its own would hide.
