# 0011. `--base` compares the base's findings with the head's; added lines becomes a named mode

- Date: 2026-12-02
- Decided by: the designer, on Bob's order through creator #5012 (2026-12-02, REQUIRED, from a blind outside review
  of Tao): "--base must catch problems a change causes, not only findings on added lines: keep findings on unchanged
  lines that the change caused (a changed declaration breaking an unchanged caller: compare the base's findings with
  the head's and report the new ones, line-less findings included). Added-lines-only stays as a named mode for
  gradual adoption." Bob's rule for the review: "bring the code up to the promises; never weaken the promise to fit
  the code." Spec lines and ADRs with no question to Bob; Bob is away, and this is written for his review on his
  return.
- Spec change:
  - `SPEC-report.md` WO-report-3: two modes. The comparison is the default and gets its key, how new findings are
    chosen, and its limits. Added lines is the earlier text, under `--added-lines`. The interface gains `keep_caused`,
    and `Report` gains `base_mode`. `cctao baseline test` judges change cases by the comparison. New tests.
  - `SPEC-engines.md`: WO-engines-base-run, new. It runs the same rules on a copy of the base commit, with the head's
    ignored folders and nested repositories linked in, and removes the copy every time.
  - `SPEC-cli.md` WO-cli-1: the `--base` flow and `--added-lines`; a rule that fails on the base is Failed (exit 5);
    the exit 5 next line; telemetry's `base_mode`; one validation case.
  - `SPEC-engines-common.md`: a finding with no line under `--base`, in both modes. "cctao does not run an engine at
    the base to tell" is gone.
  - `SPEC-scripted-checks.md`: the layers finding, WO-report-git-findings and WO-report-no-line name the two modes.
  - `SPEC-baseline.md`: `only_with_base` under the comparison; the house@2 citation rule's first-line limit holds
    under `--added-lines` only.
  - `SPEC-savings.md`: the runs on the base are not counted in tokens saved, and write no once-per-session key.

## Why
- **Added lines misses what Bob named.** A changed declaration that breaks an unchanged caller puts its finding on a
  line the change did not touch. Added lines drops it. Only the engines' own answer at the base tells a new finding
  from an old one, so the base is run.
- **The key is the line's text, not its number.** An insertion above moves every later finding. The text of the
  flagged line, its rule and its path say which finding is which.
- **Digits are read as `#` in the message.** Measures (`too complex (12 > 10)`, a file's line count) move with every
  edit near a long-standing problem. Reading them as equal keeps an old problem old. Names are kept, so a different
  unused import on the same line is new.
- **A finding with no line keeps its message exactly.** Nothing else tells two of them apart. An advisory id or a
  dependency's name must not be read as equal to another.
- **Only rules with a finding at head run on the base.** A rule with none has nothing new to report. That cuts the
  second run to what can matter. Change rules (git, ast-grep's count mode) already judge the change against the base,
  so running them on the base would measure nothing.
- **The base copy borrows the head's environment by links.** Engines read installed tools and dependencies from
  folders git ignores: ESLint's `node_modules`, PHPStan's `vendor`, Dart's `.dart_tool`, a compile database. A bare
  copy would fail those engines, or worse, give them a different answer. Copying those folders costs too much.
  Installing the base's own dependencies would reach the network and change the machine. So the copy links the
  head's ignored entries and nested repositories. cargo keeps each package's build apart by its path, so linking
  `target` reuses the head's built dependencies and overwrites nothing. SwiftPM's `.build` is not kept apart that
  way, so Periphery builds the base in a folder of its own. The cost of linking is a stated limit: a problem that
  only a dependency upgrade causes, at an unchanged line, is not new.
- **The copy changes nothing in the repository.** ccvcslib's `make_working_copy_at` (v0.2.1, the pinned tag) makes a
  separate clone that borrows the stored objects. It adds no worktree entry, branch or index change. Links are removed
  as links, so the removal can never reach the head's folders.
- **A rule that fails on the base is Failed, never compared against nothing.** Comparing against an empty base would
  report every old finding as new, a silent different answer. Exit 5 says the comparison could not be made, and
  the next line points to `--added-lines`.
- **The base's runs save no tokens.** An agent without cctao runs its linters once, on its own tree. Counting the
  second run would inflate the savings, as the git entry's and the layer engines' runs would.
- **Added lines stays, by name.** A repository adopting cctao may want only what its lines add, and a base that no
  longer builds can still be checked. It is the same filter as before, so nothing that relied on it changes
  meaning.

## Not chosen
- **Keeping added lines as the default and making the comparison a flag.** Bob named the comparison as what
  `--base` must do, and added lines as the named mode.
- **Matching by line number through the diff's hunks.** That needs a line map from base to head for every file. It
  still fails for a block moved within a file, which the line text matches.
- **Matching with the message exactly, digits included.** That would report every long-standing measure as new
  after any nearby edit.
- **Running the base with its own fresh dependencies.** That needs an install, the network, and changes outside the
  repository.
- **Falling back to added lines for a rule that fails on the base.** The answer would change meaning without a
  word.
