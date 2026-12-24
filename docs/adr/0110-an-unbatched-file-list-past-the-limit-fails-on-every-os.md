# 0110. An unbatched file list past the limit fails on every OS

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-engines' pick (#15251, engines-ff-batches, built at fb041fd6
  and 9393e1a4, cleared by Kong's request check).
- Spec change: SPEC-engines, "Paths on a command line go in batches", names mypy, Clang-Tidy, ShellCheck and PHPStan.
  Each is handed cctao's file list but cannot narrow, so it is never batched. A run of theirs whose command line
  would pass the limit is Failed before the engine runs, with the why vulture's rule gives (ADR 0102), on every OS.

## What changes
- These four take cctao's file list on the command line (`mypy_cmd.rs:14`, `clang_tidy_cmd.rs:11`,
  `shellcheck_cmd.rs:18`, `run_phpstan.rs:33-38`). They are cannot-narrow rows, so ADR 0092 never batches them.
- A list past 32,767 characters ran on macOS and Linux, and failed at spawn on Windows with no why naming the
  limit. It now fails before the run, the same way on every OS.

## Why
- ADR 0092 holds every OS to Windows' limit, so a check gives the same answer wherever it runs and keeps one code
  path.
- They cannot be batched without changing their answer, so the only other outcome is the system's refusal. A why
  that names the limit is better than a refusal at spawn.

## Not chosen
- **The limit on Windows only:** the same repository would check on macOS and fail on Windows, and macOS would never
  run that branch (ADR 0092, Not chosen).
