# 0014. A narrow check runs a narrow engine; the engines that cannot are named

- Date: 2026-12-02
- Decided by: the designer, on Bob's order through creator #5012 (2026-12-02, REQUIRED, from a blind outside review
  of Tao): "Narrowing paths must cut the work: pass the paths to each engine that accepts them, so a narrow check
  runs a narrow engine; say per engine which cannot." Bob's rule for the review: "bring the code up to the promises;
  never weaken the promise to fit the code." Spec lines and ADRs with no question to Bob; Bob is away, and this is
  written for his review on his return.
- Spec change:
  - `SPEC-engines.md`: WO-engines-narrow, new. It sets the promise, keeps the engines' own exclusions, makes a rule
    with no file under the paths not applicable, and gives a table of how each engine narrows and which cannot.
    WO-engines-1's `only` cuts the work as well as the findings.
  - `SPEC-cli.md` WO-cli-1: `<path>...` limits the work.
  - `SPEC-baseline.md`, Which outcome wins: where "no file under the paths given" sits.

## Why
- **Same answer, less work.** Narrowing must never change what is found under the paths. Otherwise `cctao check
  <file>` would be a different check from `cctao check` cut to that file. So the proof per engine is a test that the
  narrowed findings equal the whole run's, cut.
- **Some engines check files they are given by name even when their settings exclude them.** ruff, SwiftLint and
  RuboCop have a flag that keeps their exclusions for named files. Without it, a narrow check would report files
  the repository told the engine to skip.
- **Whole-program checks cannot narrow.** Code nothing uses (vulture, Periphery), one lockfile (cargo-audit), a
  package graph (the layer engines) and the whole change (git) are questions about everything. A narrower input
  gives a different answer, so they run as before and say so in ENGINES.md. pylint's two cross-module checks are the
  same. clippy and golangci-lint narrow to the packages that hold the paths, the finest unit their builds have.
- **A rule with nothing under the paths is not run, and is not clean.** Running it would cut every finding away. Calling
  it clean would claim a check that did not happen. It is not "covers nothing" either: the rule file is fine, and
  the person narrowed the run. Not applicable, with its why, says what happened.
- **The table is checked against each engine, not taken on trust.** The rows come from each engine's command line,
  and the engines lead confirms each on a throwaway folder before coding it, as the default file sets were. A row
  that fails the same-answer test moves to "cannot".

## Not chosen
- **Narrowing every engine by its file list.** That would give whole-program checks a partial program, and their
  answer would change without a word.
- **Narrowing clippy to files.** cargo builds and checks crates, not files. Cutting its findings after a
  package-level run is the narrowest true answer.
- **Making a rule with no file under the paths covers-nothing (exit 6).** That code means the rule file is wrong, and
  here it is not.
