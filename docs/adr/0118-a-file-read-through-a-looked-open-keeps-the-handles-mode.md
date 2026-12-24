# 0118. A file read through a looked open keeps the handle's mode

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-cli's pick (#15471, finding tuyzwqmq#1). The pick is taken.
- Spec change: SPEC-cli, "How cli writes a whole file". A file cli read through a looked open, checked against the
  look (`cctao state`'s config), keeps the mode of the handle that open returned when it is rewritten, not a mode
  read again from the path. That is permission bits only, on unix, and no mode elsewhere.

## What changes
- `cctao state` reads its config through `open_looked`, which checks the opened file against the look. Then it took
  the mode with `files.read_info` on the path (`write_state_switch.rs:30`), which follows the path again. A file
  swapped in between could give the rewritten config its mode, a world-writable one included.
- The mode now comes from the metadata of the handle `open_looked` returned, the file the look checked.

## Why
- **The looked open exists so that what cctao uses is the file it checked.** Reading the mode from the path again
  undoes that for the mode alone.
- **The cost is nil.** The handle is already open.

## Not chosen
- **Keeping `read_info` and dropping the finding under the stated race in SPEC-cli's "What is left":** that limit
  is about the state folders between looks. Here the fix is one call, with no new seam.
