# 0076. program-path holds the shared path-text helpers

- Date: 2026-12-22
- Decided by: the designer, on Coord-procio's question (#11426, Kong-check on WO-procio-39), under Bob's house design
  rule 1 (2026-12-13). It widens ADR 0063, which scoped program-path to finding programs.
- Spec change (SPEC-layers, what the procio lane's crates hold): program-path also holds the pure path-text helpers
  more than one crate needs: `strip_verbatim_disk`, `folder_marked`, `separator_program` and `found`. Engines' and
  cli's own copies of `strip_verbatim_disk` call program-path's instead.

## What a user sees
Nothing. The same paths are read the same way.

## Why
- Each function lives in the lowest crate that covers all its callers, and nothing is copied (house design rule
  1). host, ports-fakes, procio, engines and cli all need these helpers. program-path is `pure` and depends on
  nothing, so every kind may depend on it (SPEC-layers' table).
- The helpers are path text with nothing behind them, the same kind of code program-path already holds.

## Not chosen
- **A new pure crate for path text:** it would hold four functions beside a crate that already does path text, and
  a new crate folder is creator's to make, which held WO-procio-31 for days.
- **Keeping each copy where it is:** engines and cli already hold `strip_verbatim_disk` apart from procio's, which
  house design rule 1 forbids.
