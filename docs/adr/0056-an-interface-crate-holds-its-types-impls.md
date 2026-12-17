# 0056. An interface crate holds its plain types' trait impls and constructors

- Date: 2026-12-17
- Decided by: the designer while Bob was away. It takes procio's pick from wave 1 (Coord-procio #8581, through
  Orc-Tao #8582).
- Spec change: SPEC-layers, the `interface` row. Beside its traits and their plain types, an interface crate holds
  those types' derived and standard trait impls (`Display`, `Error` and the like) and their constructors (`Cmd::new`).
  It still holds no other code.

## Why
- Rust's orphan rule lets only the crate that owns a type implement a standard trait such as `Display` or `Error` for
  it. ports owns `ProcError`, `FileError` and `RepoError` (ADR 0054), so their impls can live nowhere else.
- A constructor is part of a plain type, not behaviour behind it.
- SPEC-layers already counts the same set as a type's own when it says what a ZUT may use: plain types, their
  derived traits and their constructors. The `interface` row now matches it.
- The line "no other code" stays. The kind still means that nothing in it does work: no I/O, no logic, and no
  function a caller would need a fake for.
