# 0016. Uninstall removes the running binary last, and never points at it once it is gone

- Date: 2026-12-02
- Decided by: the designer, on Nagatha's finding rlumzlvs#2 (sev 2, `crates/cli/src/app/run_uninstall.rs:49`),
  brought by Coord-cli (#5162, #5163, #5168). Bob is away; it is for his review.
- Spec change: `SPEC-cli.md` WO-cli-4, `cctao uninstall`, gains the order of removal and the `next:` line of a
  failure.
  - The running binary, when the record names it, is the last file removed.
  - Once it is gone, a failure before the record is removed names the record and the folders still there, to remove
    by hand.
  - A failure after the record is removed keeps its line, which names the folders.
- The text first went in as an amendment to ADR 0010 (develop 8db4bb4). Nagatha's lkpmqvkk#1 moved it here: a new
  decision gets its own ADR.

## Why
- **The line told the user to run a program that was gone.** cli removed the running binary before every other file.
  A later failure then said "run cctao uninstall again", on Unix and on Windows, when the program that line names had
  already been deleted, or moved into the temporary folder on Windows.
- **With the binary removed last of the files, "run it again" is true.** A failure on any other file leaves it in
  place, and the record is still there to uninstall from.
- **Once it is gone, nothing left needs cctao.** Only the folders install made and perhaps the record remain. Removing
  them by hand needs no program, so the line names each one.

## Not chosen
- **Naming a copy to run instead.** On Windows the moved file would serve. On Unix the deleted binary leaves no copy
  at all.
- **Removing the binary after the folders.** Its own folder would still hold it when that folder's turn came, so the
  folder would be left behind.
