# 0123. The state config's handle mode owes no test row

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Orc's question #16080 (Kong #15812 item 2, Coord-cli #15917),
  chased by Director #16093. Orc's pick (a) is taken.
- Spec change: SPEC-cli, How cli writes a whole file. A sentence says that reading the mode from the handle, not
  from the path, owes no test row, and why.

## What changes
- **What Kong asked for:** a cli test row proving that `cctao state`'s rewritten config takes its unix mode from the
  handle open_looked returned, not from the path (ADR 0118).
- **Why no test can tell them apart:** open_looked refuses a file that is not the one the look checked, so the
  handle and the path name the same file until the read. A chmod changes both alike. The two modes differ only
  when the file at the path is replaced between the open and the mode read. A test can arrange that only through
  a seam in write_state_switch that the product never uses.
- **So no row is owed.** The property rests on the code reading the handle's metadata (`switched`,
  `write_state_switch.rs:35`), which Kong's review checked: write_config no longer calls `read_info`. cli's
  conditions record it as checked in review, not as a missing test.

## Why
- House design rule 8: a test that needs extra structure to be written is a warning, never a reason to add
  structure for the test alone. Global rule 1: new code carries nothing kept only for tests.
- The file read and its rechecks stay on std (SPEC-cli, ADR 0079), so there is no `Files` stand-in to give the
  handle a mode of its own.

## Not chosen
- **A test seam in write_state_switch** (Orc's option b): structure the product does not use, added only so a
  unit test can stage the race.
