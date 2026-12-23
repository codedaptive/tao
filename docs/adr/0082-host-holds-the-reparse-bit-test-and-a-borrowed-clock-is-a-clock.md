# 0082. host holds the reparse-point bit test, and a borrowed clock is a clock

- Date: 2026-12-23
- Decided by: the designer while Bob was away. It takes procio's pick (#13299) on three findings against procio's
  squash wxmsylsv (develop 37c6acc4), under Bob's house design rule 1 (2026-12-13).
- Spec change (SPEC-layers):
  - The `host` bullet: host exports `is_reparse_point(attributes: u32) -> bool` on every platform. It returns true
    when Windows file attributes carry `FILE_ATTRIBUTE_REPARSE_POINT` (`0x400`). cli calls it, as it already uses
    host's two open flags, and keeps no copy.
  - The `interface` row: beside what ADR 0056 lets it hold, an interface crate may hold impls of its own traits for a
    reference that only pass each call on (`&C` for any `C` that has the trait).
  - What ports promises: `Clock` for `&C`, for any `Clock` `C`, sized or not, which gives exactly what `C` gives.
  - "procio has no clock of its own": a caller lends a reference, so `Procio<&dyn Clock>` needs no wrapper.

## What a user sees
Nothing. The same files are refused the same way, and the same clock is read.

## Why
- **is_reparse_point lives in host.**
  - Its callers are host (its opens, append_file and wof_probe) and cli (its looks under the home folder). cli
    still keeps its own copy (`crates/cli/src/is_reparse_point.rs`), which house rule 1 forbids, and that copy goes.
  - host is the crate cli already takes Windows file-open details from, the flags `OPEN_REPARSE_POINT` and
    `BACKUP_SEMANTICS`. The bit test belongs with them.
  - It is a pure function, and an implementation crate may hold one. A crate's kind says where side effects may
    live, not that each of its functions has one (SPEC-layers, What a ZUT may use).
  - Exporting it on every platform lets its ZUT run on the Mac. Only its callers are Windows code.
- **`Clock` for `&C` lives in ports.**
  - Rust's orphan rule lets only the crate that owns `Clock` implement it for every `&C`. A wrapper type in each
    caller would copy the same three forwarding methods, which house rule 1 forbids. cli's `BorrowedClock` (`crates/cli/src/app/ports_of.rs`) is one, and it goes.
  - The impl passes each call on and holds no state. So the `interface` kind's "no other code" still holds: nothing
    in it does work, and no caller needs a fake for it.

## Not chosen
- **is_reparse_point in program-path:** program-path holds the rules for finding a program and path-text helpers
  (ADR 0063, ADR 0076). An attribute bit is neither. A logic crate cannot reach host, so if one ever needs the test,
  it moves to a pure crate then.
- **A wrapper type for a borrowed clock in each caller:** that copies the forwarding, and it is what the impl removes.
