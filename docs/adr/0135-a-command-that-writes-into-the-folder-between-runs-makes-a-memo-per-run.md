# 0135. A command that writes into the folder between runs makes a memo per run

- Date: 2026-12-25
- Decided by: Coord-engines and Orc-Tao while Bob was away (Coord-engines #16735, Orc-Tao #16740); the designer agreed
  and wrote the line (Orc-Tao #16743).
- Spec change: SPEC-engines. A new bullet says a command that writes into the folder between runs makes a
  `ProbeMemo` per run. The listing bullet (ADR 0127) now reads "once per memo": at most once per command, or once per
  run where the command writes into the folder between runs. SPEC-engines-common's "One answer everywhere" line
  says the same of the version probe.

## What changes
- ADR 0127 had git's listing of the rule file's folder taken at most once per command, shared through the memo the
  program makes per command (SPEC-engines, in the run's `ProbeMemo` since #16726).
- `cctao baseline test` writes into the folder between its runs. `run_change_case` runs a case's rule on the
  committed base, writes the case's files, and runs the rule again in the same folder
  (`crates/cli/src/app/run_change_case.rs:61-63`). So `BaselineWorld::real` gives each `run_rules` call its own
  `ProbeMemo::default()`.

## Why
- **A memo must not outlive what it remembers.** A listing remembered from the base run would leave out the files
  written for the change, and the second run would judge the wrong files.
- **The probe's answers go with it.** The listing is held in the same `ProbeMemo` as the version probe's answers
  (#16726), so a fresh memo also probes each engine again: one version probe per engine per run. Only `cctao baseline
  test` pays that, and it runs a few rules over small case folders.

## Not chosen
- **A listing memo of its own, apart from the probe's,** so that only the listing is taken again. It would change
  `EnginePorts` and cli, which #16726 kept as they are, to save a version probe in one command.
- **Clearing the listing in a shared memo between runs:** the memo would then have two lifetimes, and every caller
  would have to know when one ends.
