# 0102. A whole-program engine is never batched

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-engines' pick (#15045, engines-ff-batches). This text first
  sat in ADR 0092 as a later section; it moved here because each new decision is its own ADR (Kong #15136).
- Spec change: SPEC-engines, "Paths on a command line go in batches", gains a line for an engine that judges the
  whole program.

## What changes
- vulture passes every git-ignored Python path in one `--exclude=` argument (`vulture/exclude_arg.rs:10-40`). The
  batching line (ADR 0092) did not say what happens to one argument that holds many paths.
- A whole-program engine is never batched. When its command line would pass 32,767 characters, the rule is Failed
  before the engine runs, with a why naming the limit.
- vulture's own bound of 98,304 bytes on that argument goes.

## Why
- Splitting the run would split the program the engine judges, so the batches would not give the one run's answer.
- The 98,304-byte bound sits above the 32,767-character limit, so it can never be the one that stops the run.

## Not chosen
- **Batching vulture's paths:** each batch would judge part of the program, and code used only from another batch
  would read as dead.
