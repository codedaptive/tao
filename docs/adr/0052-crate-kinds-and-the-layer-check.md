# 0052. Each crate states its kind, and cli checks the layers

- Date: 2026-12-17
- Decided by:
  - The rule and the process: Bob, through the house design rule (2026-12-13) and the brief "Test clean-up, every
    team" (2026-12-17, creator #8343).
  - The key's name, the kind words and each crate's kind: Orc-Tao in wave 0 (#8420, #8439).
  - What the check judges, and the answers below: the designer, while Bob was away.
- Spec change: new SPEC-layers, holding these:
  - the kind key `[package.metadata.tao] kind`;
  - the six kinds and what each may depend on;
  - Tao's crates and their kinds, with today's breaches;
  - cli's layer check and its allowlist;
  - tests per kind;
  - `CONDITIONS.md`.
  SPEC-cli's tests point at it.

## Why
- **Kong's finding on rules #8410:** wave 0 added a key that no spec defined. The key is Ting's form under Tao's
  name, so each repository's own key says whose check reads it.
- **`interface`, singular:** every other kind word is singular, and Ting uses the same word.
- **Two judges:**
  - engines' `layers` check is a product check, a straight order of folders that a rule file sets up. The house table
    is not a straight order: logic and implementations sit side by side, and neither may depend on the other.
  - So cli keeps the brief's own check, a test in the program. Making the kind table a cctao check that every team
    could take would grow the product, so it is listed for Bob.
- **Any interface for an implementation:** "the interface it implements" (Ting's plan) cannot be seen in a
  dependency graph. The point of the rule is that implementations do not reach each other, and the table already
  forbids that.
- **Normal dependencies only:** contract suites and real-engine tests need real implementations as dev
  dependencies. Jin's depth warning and the test levels judge tests. cli's build dependency on ccvcslib serves the
  program.
- **What a ZUT may use from another crate** (Orc-Tao #8485 to report #8482, written in by the designer): data and
  pure code, for real. Nothing sits below either of them, so the test still proves one level (house rule 5), and
  rule 11 already lets a ZUT use pure code for real. Reaching logic or an implementation adds a level, so that test is
  a ZIT.
- **Pure by the function, not by the crate** (Orc-Tao #8507, cli #8505): 13 cli unit tests call pure functions that
  live in logic crates (engines' tested_line and newer_warning, report's out_of_play and change_rule_ids). The first
  wording keyed "pure" to the crate's kind, which made those tests ZITs. Rule 11 ("pure code") and house rule 3
  ("small pure helpers ... can be called directly, because nothing sits below them") judge the code itself. Moving
  the functions to a pure crate only to change a test's level would be churn: house rule 1 moves a function when a
  caller cannot reach it, and cli reaches engines and report.
- **Level by what the test runs** (Orc-Tao #8519, Coord-cli #8517):
  - Rule 11 defines a ZUT by what it uses for real. So a test whose path does no I/O is a ZUT, and a seam driven by
    stand-ins is a unit test's stand-in (house rule 5).
  - SPEC-cli's old ZIT line, "drives the zone in process through its seams", called such tests ZITs. It now says
    what SPEC-layers says.
  - A function whose test keeps off the disk only because a parameter is None (cctao check's home) is house rule 8's
    warning. It goes on the wave's list, and the test is not moved up a level.
