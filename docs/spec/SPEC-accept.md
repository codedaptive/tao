# SPEC accept: the report file and SwiftLint for real (2026-11-18)

Governed by: MISSION-temperare Done ("`make accept` passes, and Bob reads its report"); the report is named as a
path. Owner: the orchestrator (`Makefile`, `crates/cli/tests/validation`). Both land before Tao is used on moot.

## WO-orc-accept-1: make accept writes a report file
- `make accept` writes one markdown report to `$(ACCEPT_REPORT)`, default `target/accept-report.md` (the repository
  stays useful alone; no team path in it). The team's runs set `ACCEPT_REPORT` to a path of their own.
- Head: commit, date, `cctao --version`, and each engine's version or `not available (cctao: <why>)`, the reason
  `cctao rules --json` gives (an installed engine can still be not available; mission 5's term).
- One section per check, by Done number (Done 1 ... Done 8, plus the SwiftLint check below, and the clippy line of
  SPEC-engines, params.allow into clippy), each with: what it set up (one line), what it saw (the `cctao` exit code
  and the finding lines or counts it asserted on, quoted from cctao's output), and
  `Result: PASS | FAIL | NOT RUN (<why>) | OFF <platform> (<why>)`.
- **OFF** is a check kept off this platform by a gate (SPEC-platforms, Gates). `<platform>` is `macos`, `linux` or
  `windows`, and `<why>` is the gate's reason: what the platform lacks. A gated check still writes its part, saying
  OFF, so a check kept off a platform can be told apart from one that wrote nothing. OFF is not NOT RUN: it changes
  no exit code.
- **Done 2 runs both compare modes,** each its own case and part: `--base <rev>` alone (the engines run on the
  base and the head; only the added violation is reported) and `--base <rev> --added-lines` (SPEC-cli, check). Each
  passes only when the base's violation is left out and the added one reported.
- Every case `checks.txt` lists writes exactly one part. A case with no part is a failed check, named as missing.
- Last line: `N passed, F failed, R not run, O off`. The file is written even when a check fails.
- Test output on the terminal stays as today.
- Exit: a failed test run keeps its own code. When every test passed but any check is NOT RUN, `make accept` exits 3
  after writing the report, with the NOT RUN count on stderr: NOT RUN is never a pass.

## WO-orc-accept-versions: each engine's tested lines (milestone tao 10, ADR 0015)
- **An engine's acceptance examples** are its Done 9 cases (SPEC-engines-common, WO-cli-done9), and for the git,
  cargo-metadata and swift-package entries their scripted-checks cases (SPEC-scripted-checks), together with the
  `cctao baseline test` cases of every built-in rule that names the engine (SPEC-baseline, Cases).
- **A line is tested** when those examples pass at a version of the line, in `make accept` on the Mac, the one proof
  machine (SPEC-platforms). The engines lane adds a line in a change
  whose own proof run passes the engine's examples at a version of that line, and the change cites that run's
  report. A cctao without the line would read the engine as not available and could not run the examples, so the
  line comes with its proof, never before it. A change whose proof run fails is sent back like any other.
- **How many versions the run carries:** one per engine, the version installed on the Mac. So v0.7.0 lists, for each
  engine, the line the Mac holds. A machine holding a version in no listed line fails
  that engine's examples as not available, never as a pass. A second line is carried only by installing it beside
  the first and running the examples with PATH pointed at each in turn. An order that wants it adds the install
  and the run; none is planned for v0.7.0.
- **The report:** the head of the accept report gives each engine's version, as now, and the line it falls in or
  `untested`. A section `Tested lines` lists each engine's lines from the code and the version this run proved, if
  any.
- **Release:** a cctao release lists only lines its proof runs proved (SPEC-platforms, Release). After an engine
  ships a new minor version, the lines move by an engines order that adds the new line once a proof run passes it.

## WO-orc-accept-2: SwiftLint run for real
- A validation test, in the report as "Done 1 (SwiftLint)": a throwaway repository the test makes, a rule file with
  one rule `engine = "swiftlint"`, `check = "force_cast"`, and a fix text; a Swift file holding `as!`.
  `cctao check` reports it with rule, path, line and fix, exit 1. A second Swift file without `as!` passes, exit 0.
- No `.swiftlint.yml` in the throwaway repository beyond what the test writes; the repository is removed after.
- SwiftLint absent: the check is NOT RUN with the reason, never PASS.
