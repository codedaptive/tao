# 0116. The base copy's removal line goes to the caller's writer

- Date: 2026-12-24
- Decided by: the designer while Bob was away, on Coord-engines' pick (#15406; Kong's request check on
  engines-tao4-base-copy-sink, Orc #15384). The pick is taken.
- Spec change: SPEC-engines, the base copy. A copy that cannot be removed writes its line,
  `cctao: cannot remove the base copy <folder>: <e>`, to the writer the caller passes, not to stderr. cli passes its
  stderr, through the escape every command's output goes through.

## What changes
- `run_rules_at_base` takes a writer as its last parameter, and the removal line goes there. engines wrote it to
  stderr itself before.
- The line's text, the output and the exit code are unchanged.

## Why
- **engines is a logic crate** (SPEC-layers). It writes nowhere of its own; side effects stay at the edges, and cli
  is the one crate that joins them (house design rule 3).
- **Everything cctao writes goes through one escape** (SPEC-cli, ADR 0099). The folder in the line comes from the
  repository and the error from the OS. Written by engines straight to stderr, it went around that escape.

## Not chosen
- **Returning the line in the result for cli to print:** the run's result type would change for one line that
  changes no outcome.
