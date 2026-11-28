# SPEC accept: the report file and SwiftLint for real (Designer-Temperare, 2026-11-18)

Governed by: Bob #262; MISSION-temperare Done ("`make accept` passes, and Bob reads its report"); creator #258 (name
the report as a path). Owner: the orchestrator (`Makefile`, `crates/cli/tests/validation`). Both land before
Temperare is used on moot.

## WO-orc-accept-1: make accept writes a report file (S-31)
- `make accept` writes one markdown report to `$(ACCEPT_REPORT)`, default `target/accept-report.md` (the repository
  stays useful alone; no team path in it). The team's runs set
  `ACCEPT_REPORT=/Users/bob/devlop/team-temperare/design/Designer-Temperare/ledger/reports/ACCEPT/accept-<main short sha>.md`.
- Head: commit, date, `tm --version`, and each engine's version or `not available (tm: <why>)`, the reason
  `tm rules --json` gives (an installed engine can still be not available, S-20; mission 5's term).
- One section per check, by Done number (Done 1 ... Done 8, plus the SwiftLint check below, and S-30's clippy
  line), each with: what it set up (one line), what it saw (the `tm` exit code and the finding lines or counts it
  asserted on, quoted from tm's output), and `Result: PASS | FAIL | NOT RUN (<why>)`.
- Last line: `N passed, F failed, R not run`. The file is written even when a check fails.
- Test output on the terminal stays as today.
- Exit: a failed test run keeps its own code. When every test passed but any check is NOT RUN, `make accept` exits 3
  after writing the report, with the NOT RUN count on stderr: NOT RUN is never a pass (S-34).

## WO-orc-accept-2: SwiftLint run for real (S-31)
- A validation test, in the report as "Done 1 (SwiftLint)": a throwaway repository the test makes, a rule file with
  one rule `engine = "swiftlint"`, `check = "force_cast"`, and a fix text; a Swift file holding `as!`.
  `tm check` reports it with rule, path, line and fix, exit 1. A second Swift file without `as!` passes, exit 0.
- No `.swiftlint.yml` in the throwaway repository beyond what the test writes; the repository is removed after.
- SwiftLint absent: the check is NOT RUN with the reason, never PASS.
