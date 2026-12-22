# 0075. Native paths for engines, `/` paths for findings

- Date: 2026-12-22
- Decided by: Orc-Tao (#11379), answering Coord-engines #11377. No document settled it. It records what engines
  already does.
- Spec change (SPEC-platforms, Other differences on Windows, item 6): on Windows an engine gets native paths on its
  command line and in the configuration cctao writes for it; globs stay `/`-separated; a finding's path keeps
  `RelPath`'s `/` form.

## What a user sees
Nothing new. Reports, exceptions and `--base` comparisons use `/` on every platform, and engines on Windows are
handed paths in the form they read.

## Why
- An engine on Windows is a Windows program, and a native path is the form it is sure to read.
- A rule file and a report are shared across machines. If a finding's path changed with the platform, an exception
  written on a Mac would not match on Windows, and a base run on one machine could not be compared with a head run on
  another.
- Only tests that compared Unix path strings change (engines-win-separators).
