# SPEC baseline: the rules Tao comes with (2026-11-20)

Governed by: the mission as of 2026-11-20 (What it must match 4, 5, 6, 7, 8, 12; Done 10); note 17 sections 2 to
4; note 16 rows 1.2 to 1.17. Milestone M8. Lanes: rules (the sets, the rule-file keys), engines (embedded rule
text, thresholds), report (new lists), cli (commands, exit codes), orc (docs). The linters are
SPEC-engines-common.md.

## What the baseline is (note 17, 4.1)
- **Sets of rules that ship inside `cctao`,** each a rule file of its own in the same format, embedded in the binary
  (the rules lane keeps them under `crates/rules/baseline/`). A rule lives in a rule file and nowhere else; the
  baseline is rule files too (What it must match 4).
- **Four sets, versioned** (note 17, two layers, the comment rules alone, and hardcoded paths): `standard` (what
  any team would take, per language and for any language), `house` (ours and not everyone's: small files, booleans
  as bitmaps, localization, Swift Testing), `comments` (standard@2's comment rules alone, for a repository that takes
  no other set; comments@1 below) and `paths` (a string naming one machine's folders or the team's tools; paths@1
  below).
  A set's version is a whole number. A released version is frozen: a later change is the next version, and `cctao` keeps
  every released version, so a repository's results move only when its rule file moves. So the released sets'
  prose that says "Tessera's unused-export" or "Tessera's graph" (standard@1, house@1, house@2) stays as released;
  a set's next version, made for any other reason, says Ting (SPEC-engines, ting).
- **A rule file takes sets by name and version:** top-level `baseline = ["standard@1", "house@1"]`. Without the key,
  nothing changes from today.
- **Ids:** every baseline rule's id starts `tm-` (`tm-rust-no-unwrap`); a repository's own id may not (a Problem). An
  id is never reused: a rule taken out of a later version is listed there as retired, and `cctao rules` shows it so.
- **The repository wins, in its own file:** `[[override]]` with `rule = "<baseline id>"` and any of `severity`,
  `off = true`, `paths`, `exclude`, `params`, `library` or `sample` (SPEC-rules; ADR 0072). An override of an id the taken sets do not hold is a Problem. An
  exception names a baseline id like any other.
- **Params a set needs from the repository** (the entity types for `tm-house-no-stored-bool`) come through the
  override's `params`. A rule whose required param is not given is not applicable, with that reason.
- **Each baseline rule carries:** `enforces` (the house-rule line or practice it enforces, with its skill or source),
  `leaves` (what its stock check does not cover, from note 17's table), and its cases (below). These are rule-file
  keys a repository's own rules may also use.

## Which rules apply (note 17, 4.2)
- A baseline rule whose paths match no file in the rule file's folder (tracked, or untracked and not ignored, as
  for ShellCheck's files, SPEC-engines-common; the files of an untracked nested git repository are not counted,
  since it is another repository, checked through its own rule file) is **not applicable**: listed in the report's
  `not_applicable` with its count, never a finding, never "not available", and exit 0 by itself. A repository with
  no Swift has no Swift rules to fail.
- A repository's **own** rule whose paths match no file, by the same count, **covers nothing** (note 16, 1.11): listed in
  `covers_nothing`, and the run's exit is 6 when nothing ranks above it.
- **A rule whose `exclude` covers every path** (`**`, or `**/*`), or one of whose `outside_kits` has such a path
  (SPEC-rules, `Scope::excludes_every_path`), matches no file whatever the folder holds: it gets
  the no-file outcome above (not applicable, or covers nothing for a repository's own rule) without any listing,
  and never reaches its engine.
- **No file the engine checks counts the same:** where cctao itself hands the
  engine its files (ShellCheck first; SwiftLint, which is named every Swift file the rule covers, ADR 0122), a rule
  whose paths match files but none the engine checks (no shell script, or no Swift file, among them) ran nothing: the
  engine is not started, since SwiftLint given no file would lint the whole folder. A repository's own such rule
  covers nothing, as above; a baseline rule is not applicable, with the why "no file its engine checks". Neither is
  ever plain clean. Where the engine walks the folder itself (ruff, pylint, vulture; SPEC-engines, The files an
  engine checks), cctao cannot tell, and only the paths test above applies.
- **When git cannot list the folder, every rule fails** (Bob 2026-12-21, ADR 0071). The no-file tests above need
  git's listing of the rule file's folder. When git cannot give it (the worktree's `.git` is broken, ccvcslib stops
  git under load, or git fails to start) in a folder inside a git repository, each rule that would need the listing
  fails: its outcome is Failed with git's error as its why, and the run's exit is 5 unless an earlier code
  applies (SPEC-cli, WO-cli-2: the first that applies wins). Git's error is the one the `Repo` port gives for
  the listing, which is ccvcslib's: ccvcslib names the kind of failure and drops git's own stderr, so a garbage
  `.git/HEAD` reads `not a working copy`. Nothing runs
  without the test, so a check never passes on rules that skipped it. A refused rule stays refused, and a rule whose
  `exclude` covers every path keeps its no-file outcome, since neither needs the listing. Under `--base`, cctao
  resolves the base before any rule runs, and a git error there, git absent included, is exit 2 (SPEC-cli, WO-cli-2:
  base does not resolve). Past that, engines' base step (finding the repository's top and making the base's copy)
  needs git as the listing does, and git failing there inside a repository is treated as a failed listing: each rule
  is Failed with the `Repo` port's error, exit 5 unless an earlier code applies. Where making the base's copy fails,
  the why puts the copy's folder in front of that error, `cannot make the base copy <folder>: <error>`; where the
  copy's temporary folder cannot be made, it is `cannot make the base copy: <error>` (ADR 0136). engines gives the same to a caller
  of its library that reaches the base step with git absent (`version control unavailable`). The exception, at the
  base step and in the listing: a rule whose engine is git, with git absent, is not available, since its own engine
  is absent (SPEC-text-and-change-rules, When it does not run).
- **Which outcome wins, for every engine:** first a refusal, which fails the rule (a malformed check, a param the
  engine does not take, a `config` for an engine that takes none); then a no-file outcome that needs no listing (an
  `exclude` covering every path); then a failed listing, which fails the rule (above); then no file (covers nothing,
  or not applicable for a baseline rule; with no file under the paths given, not applicable for any rule, as below);
  then not available (the engine absent or too old, an unknown or unlisted code); then the run. So a rule
  with a bad param fails even where its paths match no file, and a rule matching no file is never reported "not
  available" for an engine that is not installed. Two more consequences: a refused rule
  on an absent engine is failed, not not available; and an `only_with_base` rule run without `--base` is not
  applicable whatever its other outcome, since report drops that rule's outcomes. Three recorded exceptions to the
  order: a rule whose engine is git, with git absent, is not available, not failed (above); ast-grep's
  `{{param}}` refusals come after the no-file test, since the YAML is read only when there are files, so such a rule
  with no file reads covers nothing or not applicable; and outside a git repository a ShellCheck rule fails, since
  its file list comes from git, with the error the `Repo` port gives for that listing as its why, as for a failed
  listing above (with git absent, the port's `version control unavailable`). A folder in no git repository is not a failed listing; it keeps what SPEC-cli gives
  it. With git absent, cctao cannot list such a folder: a rule that needs the listing there, other than a git rule
  and a ShellCheck rule (above), is not available, with the why `git not found on PATH`, never clean (ADR 0136).
- **No file under the paths given** (milestone tao 10, SPEC-engines WO-engines-narrow): with `cctao check
  <path>...`, a rule that has files in the folder but none under the paths sits with the no-file outcome. It is not
  applicable, whoever's rule it is, with the why "no file of the rule under the paths given". A rule with no file in
  the folder at all keeps its covers-nothing or not-applicable outcome above.

## Cases: every baseline rule is shown failing (note 16, 1.3, 1.10)
- Each baseline rule has a failing case and a passing case, embedded with the set: small files and the exact finding
  the failing case must give (rule id, path, line).
- `cctao baseline test [--set <name@version>] [--json]` writes each case into a folder it makes and removes, runs the
  rule, and reports per rule: holds, broken (the failing case gave no finding or another finding, or the passing case
  gave one), or not available (the engine is absent, which is never a pass), or not applicable (the rule is set
  aside, for example its required params are not given, and is not run; also never a pass). Exit 0 all hold; 1 a
  case broke; 2 used wrongly, such as a `--set` that names no set cctao carries; 3 nothing broke but a rule was not
  available or not applicable.
- A baseline rule is admitted with its `enforces` line naming a house rule or a stock practice, or the two recorded
  cases of the mistake it came from (note 16, 1.2).

## Exceptions get an end date (note 17, 4.4; note 16, 1.6)
- `[[exception]]` gains `expires = "YYYY-MM-DD"`, required. The exception holds through that day in UTC. A missing or
  malformed `expires` is a Problem.
- Past the date the exception silences nothing: its findings come back as findings, and the report lists it in
  `expired`.
- The report carries `date` (UTC) in JSON, the day expiry was judged. A caller that caches by the code's hash adds the
  date to its key (What it must match 8 holds: `cctao` keeps no results between runs).
- Existing exceptions in our repositories get a date in the order that adds the key (Orc finds them; mortar's file is
  Orc-Mortar's to change).
- The report counts silenced findings per rule as well as in total (note 16, 1.13).

## A suppression written in the code is reported (note 16, 1.8)
- Standard rules, one per language, `kind = "quality"`, `severity = "warning"`, via ast-grep on comments and
  attributes: Rust `#[allow(...)]` and `#![allow(...)]`; Swift `swiftlint:disable`; Python `noqa`, `type: ignore`,
  `pylint: disable`; JavaScript and TypeScript `eslint-disable`, `@ts-ignore`, `@ts-expect-error`; Go `nolint`;
  C, C++ and Objective-C `NOLINT`. The fix text says the exception's home is the rule file. The stock checks that
  find a suppression with no reason (note 17's table) are standard rules too.

## What a change loosened (note 16, 1.7)
- `cctao rules --loosened --base <rev> [--json]` compares the rule file, with its taken sets resolved, at the base and
  now, and lists each loosening: a rule gone or turned off, a severity lowered, paths narrowed or excludes widened, an
  exception added or its date moved later, a set dropped or taken at an older version. Exit 0 nothing loosened, 1
  something was. It reports; whoever calls it decides who must approve. Severities rank error, then warning, then
  watch (Tao step 4.2, SPEC-rules WO-rules-9), so a rule moved to watch is a severity lowered.
- **Every weakening, with who made it** (milestone tao 10, ADR 0012; Bob's outside review, 2026-12-02: "--loosened lists
  every weakening with who made it").
  - **The kinds added,** each for a rule in force at the base and still in force now, matched by id:
    - `threshold_raised`: a threshold param is higher now (`max_complexity`, `max_lines`, `max_nesting`,
      `max_ratio`, `floor`). `before` and `after` hold the param with its value as TOML writes it inline, e.g.
      `max_lines = 100`: an entry has no other field naming the param, so a rule with two thresholds says which moved.
    - `allow_added`: a lint in clippy's `params.allow` now that the base's lacks. `after` holds it.
    - `params_changed`: any other difference in `params` (a key added, removed or given another value, a
      threshold removed). cctao cannot rank it, so it is listed as a change that may weaken. `before` and `after`
      hold the key with its value in the same form, e.g. `style = "strict"`, each absent on the side where the key
      is absent (ADR 0017).
    - `check_changed`, `engine_changed`, `config_changed`: the rule's `check`, `engine` or `config` differs. These
      are listed for the same reason. `before` and `after` hold the values.
    - `check_file_changed`, `config_file_changed`: the file a rule's `check` names (an ast-grep YAML) or its
      `config` names differs in its bytes between the base and now, the path unchanged. Editing it can make the rule
      match less. `after` holds the path.
    - `kind_to_security`: `kind` moved from `quality` to `security`. A security finding never refuses (exit 4,
      never 1), so the rule no longer stops a change.
    - `only_with_base_added`: the rule now reports only what a change adds.
  - **Also:** `kit_changed`, when a kit's `paths` differ as written; `about` is the kit, since a kit narrows the rules
    that name it in `kits` and widens what `outside_kits` leaves out. And `approvals_weakened`, when the base's
    `[approvals]` is gone or its `by` moved from `signature` to `author` (SPEC-rules WO-rules-10).
  - **Still not listed:** a change to `fix`, `library`, `sample`, `owner`, an exception's `reason` or `approved`
    alone. None of them
    changes what is found or let through. Under `[approvals]`, an exception whose approver is new is still checked
    under `cctao check --base` (SPEC-rules WO-rules-10, ADR 0023). It is not listed here, since it loosens nothing.
  - **Who made it:** each loosening carries `who`, the last commit that made it, found among the commits the head
    reaches and the base does not, as SPEC-rules WO-rules-10 finds an exception's commit: the last commit, not a
    merge, whose rule file shows the loosening against its parent's. `who` is `{"commit": "<id>", "author":
    "<Name <email>> as stored"}`, or null with a `why`: `not committed`, or `made across several commits or in a
    merge`. Text ends each line with `by <author> (<commit id, 12 digits>)` or `(<why>)`.
  - **Approval:** where SPEC-rules WO-rules-10 checks an exception, its `exception_added` or `expiry_later` entry
    carries `approval`: `"verified"` or `"not verified: <why>"`. Where nothing is checked, the key is absent.
  - Exit stays 0 when nothing loosened and 1 when something did. A caller that admits verified exceptions reads
    `approval` in `--json`.
  - cli finds `who` and `approval` and reads the two kinds of file bytes, through ccvcslib. rules compares the rule
    files and gives every other kind, reading nothing.

## Rules aim first at what an agent copies (note 17 section 3, row 1.14)
- An agent copies the nearest example, so the rules about what gets copied come first: built first in
  WO-rules-standard-1 and written first in standard@1's set file, in this order.
  1. **Dead code:** Rust rustc `dead_code`, `unused_imports` and `unused_variables` (through clippy, as `deprecated`
     is); Python ruff `F401` and `F841`. `leaves`: Swift (SwiftLint's `unused_declaration` and `unused_import` are
     analyzer rules that need a build log, which the adapter does not run); a Python function nothing calls (ruff has
     no such check); an export no other file uses (Ting's unused-export; SPEC-engines, ting). vulture and
     Periphery, moved to wave 2 right after wave 1, add their rules in the next version of the set.
  2. **A deprecated path still called:** rustc `deprecated`, as below. `leaves`: Swift and Python deprecations, which
     only a compiler or the runtime reports.
  3. **A suppression written in the code:** the per-language rules and the stock no-reason checks below.
  4. **A call into another kit's inside:** which code is inside a kit is Ting's knowledge (the kit's exports).
     It is a ting rule added to standard in the version after Ting defines the check (M6), not a rule of
     standard@1. Until then a repository writes it as its own ast-grep rule with `outside_kits` (WO-rules-8).
- The rest of standard@1 follows, as listed below.

## The sets, version 1 (standard@1, house@1)
- **standard@1** is what any team would take (note 17, after our preferences moved to house). First the
  rules about what gets copied (above), then the rest of note 17's rows marked standard: cyclomatic complexity over 10 (SwiftLint `cyclomatic_complexity`, ruff `C901`, threshold as a
  param); heavy nesting (clippy `excessive_nesting`, `max_nesting = 6`); debug output left in (clippy `dbg_macro`,
  ruff `T201`); bare or blanket except (ruff `E722`, `BLE001`); a deprecated call (rustc `deprecated`); a suppression
  written in the code (the per-language ast-grep rules above, and the stock no-reason checks: clippy
  `allow_attributes_without_reason`, SwiftLint `blanket_disable_command`, ruff `PGH004`); commented-out
  code (ruff `ERA001`, from pstack). Not ruff `RUF100`: selected alone, ruff counts every
  code a `noqa` names as not enabled, so it reports every `noqa` and never finds an unused one, which only repeats
  the suppression rule. `tm-python-suppression`'s `leaves` names it: a `noqa` that suppresses nothing is not found.
  **Every standard@1 rule is a warning,** dead code and the deprecated call included: the stock lints
  warn by default, the spec raised none, and a repository makes any of them an error with an `[[override]]`
  `severity = "error"`. Plus **what a change adds** (note 17 section 3, last row; note 18 D2 and A2):
  `tm-change-adds-sleep`, `-retry`, `-skipped-test`, `-weaker-assertion`, `-wider-catch`, each an ast-grep rule per
  language with `only_with_base = true`, `severity = "warning"`. Its `what` states the fact ("this change adds a
  sleep") and never a motive; its fix asks the author to state the cause. An added suppression is the suppression rule
  under `--base`, not a sixth rule. Known forms per language: a sleep (`thread::sleep`, `tokio::time::sleep`,
  `Thread.sleep`, `Task.sleep`, `time.sleep`, `asyncio.sleep`, `time.Sleep`, `setTimeout`); a retry (a retry
  attribute or library call, or a loop whose counter or name says retry or attempt); a skipped test (`#[ignore]`,
  `.disabled`, `XCTSkip`, `pytest.mark.skip`/`skipif`/`xfail`, `unittest.skip`, `it.skip`, `test.skip`, `xit`,
  `t.Skip`); a weaker assertion (an assertion of a known weak form: `assert!(true)`, `assert!(x.is_ok())`,
  `assert True`, `#expect(x != nil)`, `XCTAssertNotNil`, `toBeTruthy()`, `toBeDefined()`); a wider catch (`except
  Exception`, `except BaseException`, Swift `try?` and a pattern-less `catch`, an empty JavaScript `catch`,
  `catch_unwind`). Each rule's `leaves` names what it cannot see: an assertion deleted or replaced by one not on the
  list, a retry with no telling name, a wait made some other way.
  Each adapter order of SPEC-engines-common adds its language's standard rules, in the next version of the set if
  version 1 is released by then. Each rule's `leaves` says what its stock check misses.
- **house@1:** our preferences and house rules. From note 17's rows marked house: no unwrap/expect outside tests
  (clippy `unwrap_used`, `expect_used`, tests excluded by paths); no unsafe (rustc `unsafe_code`); no print for
  diagnostics in library paths (clippy `print_stdout`); no TODO left (ruff `FIX002`, SwiftLint `todo`, ast-grep for
  Rust comments); no casts past the type checker (SwiftLint `force_cast`, `force_try`, `force_unwrapping`; clippy
  `as_conversions`); no variable used once (ruff `RET504`, clippy `let_and_return`); type hints on public functions
  (ruff `ANN001`, `ANN201`); paths with pathlib (ruff `PTH`). And the small-files and entity rules: one public symbol
  per file (Rust by ast-grep, from Mortar's rule; Swift `one_declaration_per_file`), file named after its symbol
  (Swift `file_name`), at most 150 lines (Swift `file_length` at 150, tests and vendored code excluded), no stored
  Bool on a persisted entity (Swift and Rust, entity types from the repository's override, from moot's rule file v1),
  bitmaps are Int64 (a stored field on an `entity_types` type whose name ends `Bitmap` or `Flags`
  (Swift) or `_bitmap` or `_flags` (Rust) and whose type is not `Int64` in Swift or `i64` in Rust is a finding,
  `Int64?` and `Option<i64>` included (a bitmap's column is never optional); static, class and computed Swift
  properties are not stored and not checked; a bitmap with any other name is in the rule's `leaves`; as built:
  `tm-house-bitmap-int64-swift` and `tm-house-bitmap-int64-rust`), `.leading`/`.trailing`, no string literal
  as display text, Swift Testing not XCTest. Severity from the skill's own words (note 17): `error` where the skill
  says blocking, `warning` for small-files. As built: the stored-Bool rules
  and the bitmap rules (Swift and Rust), `.leading`/`.trailing` and the display-text literal are `error`; every
  other house@1 rule is a warning, the four test-economy rules included. standard@1 stays
  all-warning. `entity_types` (stored Bool and bitmaps) and `own_package` (own-kit fakes) are required params: the
  set gives no value, and a repository that takes house@1 without them gets the rule as not applicable, naming the
  param.
- **house@1, tests no larger than the code** (`25-PLAN-test-economy-2026-11-20.md` section 4; the study
  `test-bloat-study/HANDOFF-for-planning-model.md`). Four warnings, `kind = "quality"`, `severity = "warning"`,
  each with `only_with_base = true`, so only what a change adds is reported and landed tests are never judged. Each
  carries its cases from the study. They report, they never refuse.
  1. **`tm-house-test-ratio`:** the change adds more than `max_ratio` lines of test for each line of code, once it
     adds at least `floor` lines of test. Params `max_ratio = 1.5` and `floor = 40`, both changeable in the
     repository's override. Engine `git`, a new entry: the counts come from git's own diff against the base
     (read through ccvcslib, as `--base` reads it), so nothing is parsed. A file in
     the rule's scope that matches its `test_paths` param counts as test, every other file in scope as code. The
     house set gives `test_paths` per language: Rust `**/tests/**` and `**/*_tests.rs`; Python `**/tests/**`,
     `**/test_*.py` and `**/*_test.py`; Swift `**/*Tests/**` and `**/*Tests.swift`. One finding per change, placed
     at the first added line of the test file with the most added lines, so the `--base` filter keeps it and the
     reader lands on the largest part. Its `what` gives the numbers: "this change adds T lines of test for C lines of
     code (R to 1; the rule's limit is M past F lines)". Fix: "keep the tests to what the done list names, one table
     test per function, or say why." `leaves`: Rust tests inline in a `#[cfg(test)]` module count as
     code.
  2. **`tm-house-test-asserts-sentence`** (F10): a test asserts a string literal of five words or more. An ast-grep
     rule per language over `test_paths`: an assertion (Rust `assert_eq!`, `assert_ne!`, `assert!` around
     `.contains(...)`; Python `assert` and `self.assert*`; Swift `#expect`, `XCTAssert*`) whose argument is a string
     literal matching five or more words. Fix: "Assert what the code decides (a field, a code, a count), not its
     wording: a pinned sentence turns every rewording into a test change." `leaves`: a sentence built at run time or
     read from a fixture file, and an assertion made through a helper.
  3. **`tm-house-unit-test-fakes-own-kit`** (F5): a unit test fakes code of its own kit. An ast-grep rule per language
     over the unit-test paths (Rust sibling `*_tests.rs` under `src/`; Python `tests/unit/**`). It matches a fake that
     names the kit's own code: Python `mock.patch("<own>.…")` and `patch.object` on an `<own>` module, with `own` the
     kit's package from the required param `own_package`; Rust `#[automock]` or `mock!` in the kit's own files, and an
     `impl crate::…` or `impl super::…` for a type defined in a test file. Fix: "file it as a ZIT and use the kit's
     own code for real; do not fake it, and do not split the test." `leaves`: a fake through a trait imported by
     name, a closure seam, and Swift, where a protocol's home cannot be told from the test file (Ting's graph
     can, later).
  4. **`tm-house-test-setup-heavier`** (F9): a file that holds tests holds more lines of setup than of tests, the
     folder's shared setup file exempt. Engine ast-grep in a count mode: the adapter runs the language's
     test-function rule, reads from ast-grep's JSON each match's line range and the file's last line (a match of the
     root node), and counts as setup every non-blank line outside a test function. A file is reported when the change
     adds lines to it and, after the change, its setup lines exceed its test lines. The finding is placed at the
     file's first added line. Param `shared_setup` (globs) exempts the folder's shared setup file; the house set gives
     Rust `**/tests/common/**`, Python `**/conftest.py` and `**/tests/**/helpers.py`, Swift `**/*Tests/Support/**`.
     Fix: "move the setup to the folder's shared setup file, or fold the cases into one table test."
- **`only_with_base`** (a rule key any rule may use): the rule reports only what a change adds. Without `--base` it
  is not applicable, with the why "reports only what a change adds; run with --base". Under `--base` it runs on the
  base too and is compared, as every rule is (SPEC-report WO-report-3), unless its engine judges the change itself:
  `tm-house-test-ratio` (git) and `tm-house-test-setup-heavier` (ast-grep's count mode) are change rules, never run on
  the base, their findings kept as they come.
- **Thresholds** reach the engine as params (SPEC-engines-common, WO-engines-entry): cctao writes the setting into a
  temporary configuration and removes it; the repository's own engine configuration is never edited.
  The names, as built: ruff `C901` takes `max_complexity` (1-1000); SwiftLint
  `cyclomatic_complexity` takes `max_complexity` (1-1000); SwiftLint `file_length` takes `max_lines` (1-100000);
  clippy `excessive_nesting` takes `max_nesting` (1-1000). The threshold wins over the rule's own `config`. A
  threshold param on any other check, a value out of range or not an integer, or any other param fails the rule
  before anything runs. The sets use these names: standard@1's complexity rows
  `max_complexity = 10`, its `excessive_nesting` row `max_nesting = 6` (clippy counts every nested
  block and item body, so a method in an impl starts two deep and 6 leaves four levels of branches and closures),
  house@1's `file_length` `max_lines = 150`.

## house@2: the register-citation check (Tao plan step 4.4; 28-PROPOSAL-rules-registers §4.2)
- house@1 first shipped in v0.3.0 (`git diff v0.3.0 v0.4.0 -- crates/rules/baseline/house` is empty;
  house_1_tests.rs:149) and is frozen. house@2 first shipped in v0.5.0, and `house_2_is_frozen_as_released`
  (house_2_tests.rs:74, develop a7bab18) pins its digest. So the check is a new version: **house@2**
  is house@1's 36 rules unchanged, in their order, then three more. cctao keeps carrying both released versions.
- The three: `tm-house-no-register-citation-rust`, `-swift` and `-python`. Each is `engine = "ast-grep"`, `kind =
  "quality"`, `severity = "warning"`, `only_with_base = true`, with `paths` `**/*.rs`, `**/*.swift` and `**/*.py`.
  A warning never holds a landing, and `only_with_base` makes the rule report only what a change adds: a plain
  `cctao check` lists it as not applicable, so the citations already in a repository are never reported, and none is
  cleaned up because of it (§4.2: "No clean-up is ordered, and none happens by side effect").
- **What it finds.** A comment (line, block or doc comment; in Python a docstring counts as a comment), or a string
  literal inside test code, whose text holds any of:
  - an R- or S-number: `\b[RS]-[0-9]+\b` (R-369, S-29);
  - a D-number, written with or without the hyphen: `\bD-?[0-9]+\b` (D438);
  - a MOOT fact id after the word fact: `\bfacts? [0-9a-f]{8}\b`. A bare 8-hex id is not matched, since a short
    commit id looks the same;
  - a "(Bob, date)" label: `\(Bob,? ([0-9]{4}-)?[0-9]{2}-[0-9]{2}`, a full date or a month and day.
  Test code is read from the syntax, not from the path: in Rust a function under the attribute `#[test]` or a module
  under `#[cfg(test)]`, those two exactly; in Python a function named `test_*` or a method of a class named `Test*`;
  in Swift a function marked `@Test` or a method of a class that names `XCTestCase` in its own inheritance list.
  Amended to the rules as built: the narrower reading can only miss a citation in
  a test string, never report one wrongly, and the rule reports only added lines as a warning.
- `what`: "this comment or test string cites a register number, a fact id or a (Bob, date) label". `fix`, as the plan
  words it: "Say the reason, or delete the comment."
- `leaves`: a test function's name (an identifier such as `test_r26_measure` is too close to ordinary names to tell
  apart); a citation in a string outside test code; a message number such as `Orc #3807` and a question id such as
  `Q-99`; and, since ast-grep places a finding at the first line of its comment or string and `--base` keeps a
  finding by that line, a citation added inside a multi-line comment or docstring whose first line did not change;
  in Rust a test under another attribute (`#[tokio::test]`) and a module under another cfg (`#[cfg(all(test,
  unix))]`); in Swift a method of a class that inherits `XCTestCase` through another class, or a method in an
  extension of a test class; in Python a string in a decorator's arguments (pytest's `parametrize`), which sits
  outside the test function. It also reports a word that only looks like a D-number, such as `D3`.
  Since milestone tao 10, `--base` compares (SPEC-report WO-report-3; ADR 0011). So a citation added inside a
  multi-line comment is reported unless that comment already cited one at the base. The first-line limit holds under
  `--added-lines` only. house@2 is frozen, so its `leaves` text still names that limit.
- **Cases.** Each rule has its failing and passing case, as every built-in rule does (CHARTER-tao, always true 5): the
  failing case adds a comment citing a register number at the expected line, and the passing case has comments and
  a test string with none. An old citation in a touched file is shown not reported by a validation case
  (crates/cli/tests/validation, the built cctao on a throwaway repository): a file is committed with a comment citing
  an R-number; the change adds an unrelated line and a new comment citing an S-number in that file;
  `cctao check --base` reports the new comment's line alone, and `cctao check` without `--base` lists the rule as not
  applicable. A baseline change case cannot show it: the passing case's base is the empty folder, so every line of it
  counts as added.
- **Who takes it.** Neither Tao's rule file nor codeteam-jj's takes house@1 today; both take standard@1.
  Tao's (SPEC-selfcheck) takes house@2 for the three citation rules, with house@2's other 36 rules turned off
  by override for now. codeteam-jj's file is codeteam-jj's. Each can take house@2 only once the cctao it runs
  carries the set, which is the installed cctao, not develop's: the release of Tao plan step 5.

## standard@2: the comment rule (ADR 0038)
- Comments in files are deprecated (Bob, 2026-12-11; the comments skill). A team turns the rule on by taking
  **standard@2** in its rule file: `baseline = ["standard@2"]`. standard@2 is standard@1's 53 rules unchanged, in
  their order, then the rules below. standard@1 stays frozen, and cctao keeps carrying it. Ships in the next release.
- **The rules,** one per language with an ast-grep rule in standard@1: `tm-change-adds-comment-rust`, `-swift`,
  `-python`, `-javascript`, `-typescript`, `-go`, `-c` and `-cpp`, with the paths of that language's
  `tm-*-suppression` rule (Python: `**/*.py` and `**/*.pyi`). Plus `tm-change-adds-doc-comment-rust` and `-swift`
  (below).
  Each is `engine = "ast-grep"`, `kind = "quality"`, **`severity = "error"`** (Bob's word; standard@1 being
  all-warning bound version 1 only), `only_with_base = true`. Without `--base` each is not applicable, so comments
  already in a repository are never reported and none is removed because of the rule.
- **What it finds:** a comment node (line or block comment, doc comments included) that the change adds or whose
  line the change touches. The base filter decides which, as for every rule (SPEC-report WO-report-3): under the
  comparison a comment on a line whose text changed is new, and one on an unchanged line is not; under
  `--added-lines`, a comment on an added line. A Python docstring is a string, not a comment node, so it is never
  found.
- **Allowed, never found:**
  - **A licence header:** the run of comments before the first code in the file, when any comment in that run holds
    `copyright`, `licence`, `license` or `SPDX-License-Identifier`, in any case. In vendored or third-party code
    (paths under `vendor/`, `vendored/`, `third_party/` or `third-party/` at any depth) that leading run is allowed
    whatever it says.
  - **A shebang:** a comment beginning `#!` on the file's first line.
  - **A tool directive,** a comment the build, a compiler or a linter reads. At least: Python `noqa`, `type:`,
    `pylint:`, `pyright:`, `mypy:`, `fmt:`, `isort:`, `ruff:`, `pragma:` and the encoding line (`-*- coding:`);
    Swift `swiftlint:` and `swiftformat:`; Go `//go:`, `// +build`, `//nolint`, `//export` and the
    `// Code generated ... DO NOT EDIT.` line; JavaScript and TypeScript `eslint-`, `@ts-ignore`,
    `@ts-expect-error`, `@ts-nocheck`, `@ts-check`, `prettier-ignore`, `istanbul ignore`, `c8 ignore` and
    `/// <reference`; C and C++ `NOLINT`, `NOLINTNEXTLINE`, `clang-format`, `IWYU pragma` and `LCOV_EXCL`. A
    directive is still a suppression where `tm-*-suppression` says so: that warning stands.
  - **Rust `// SAFETY:`:** a comment whose text begins `SAFETY:` directly before (past other comments and
    attributes) a statement or item holding an `unsafe` block, or an `unsafe impl`.
  - **A doc comment with a compiled example:** a run of adjacent doc comments (Rust `///`, `//!`, `/** */`; Swift
    `///`, `/** */`) that holds a fenced code block (```` ``` ````): a Rust doctest, a Swift DocC snippet. Every
    comment of that run is allowed.
- **Doc comments on public items, by opt-in:** a Rust or Swift doc comment on a public item (Rust `pub`; Swift
  `public` or `open`) is not found by `tm-change-adds-comment-*`; it is found by `tm-change-adds-doc-comment-rust`
  or `-swift`, an error like the rest. A repository whose public API is documented in doc comments (ccvcslib, a
  published library) opts in by turning that rule off: `[[override]]` `rule = "tm-change-adds-doc-comment-rust"`,
  `off = true`. The opt-in covers outer doc comments only (Rust `///` and `/** */`), the `///` of Bob's list. A
  Rust inner doc comment (`//!`, `/*! */`) sits on no item, so it is `tm-change-adds-comment-rust`'s, opt-in or
  not; a `//!` run holding a fenced example is still allowed (above).
- `what`: "this change adds a comment" (the doc rule: "this change adds a doc comment on a public item"). `fix`:
  "Remove the comment. A constraint the code cannot show goes in a test that fails when it is broken; behaviour goes
  in the docs, which are written after landing."
- `leaves`: a comment added inside a multi-line block comment or comment run whose first line did not change (a
  finding sits at its comment's first line); vendored code outside the four folder names (a repository excludes its
  own with an `[[override]]` `exclude`, which leaves every comment there unfound); a licence header without any of
  the four words; a tool directive not on the list (reported until a later version lists it; an `[[exception]]`
  meanwhile); Go doc comments and JavaScript JSDoc type annotations, which are comments here; a language with no
  rule; an unfenced doc comment after a blank line that follows a fenced run, which ast-grep reads as one run with
  it and so allows. Where ast-grep cannot scope an allowed kind as written, the rules lead says so here, as built:
  the vendored header (a second rule document in the same YAML, scoped by `files` and `ignores`, when engines runs
  it), the first-line shebang and encoding line (the file's first child, by `nthChild`, when ast-grep takes it).
- **The digest:** standard@2 gets its frozen-digest test when it is released, as house@2 did, not before.
- **Cases.** Each rule has its failing and passing case: the failing case adds a plain comment at the expected line;
  the passing case adds, in that language, each allowed kind above and a docstring where the language has one. The
  doc rules' failing case adds a doc comment without a fence on a public item. A validation case (the built cctao on
  a throwaway repository) shows an old comment in a touched file not reported: a file is committed with a comment,
  the change adds a line of code and a new comment in that file, and `cctao check --base` reports the new comment's
  line alone.
- **Who takes it.** Tao's own rule file (SPEC-selfcheck) takes standard@2 in place of standard@1 once the installed
  cctao carries it; the doc rules stay on, since Tao publishes no library API. Other teams' rule files are theirs.

## house@3: the spec follows the public surface (pending; ADR 0043)
- **Pending:** built after `ccting interface` ships in Ting, and after Tao has a Ting adapter that reads it.
  Until then nothing here is built, and no set holds these rules.
- **What Bob decided:** one written document per repository. A zone's interface promises (what a call
  guarantees, what it refuses, what other zones may rely on) are sections of its SPEC; no INTERFACE file is
  written by hand. Ting generates the public surface (names and signatures) from the code.
- **The set:** house@3 is house@2's rules unchanged, in their order, then two more. Each is `engine = "ting"`,
  `kind = "quality"`, `severity = "error"`, `only_with_base = true`. Without `--base` each is not applicable,
  with the why "reports only what a change adds; run with --base". With no Ting adapter each is NotAvailable,
  never clean.
  - `tm-change-public-without-spec`: the change's `ccting interface --diff` against the base lists public items
    added, changed or removed, and the change does not carry both of these: a file it adds under the ADR folder,
    and, for each added or changed item, a line it adds or changes in a SPEC file that names the item. One finding
    per item not covered, at the item's place in the code; one finding for a missing ADR, at the first item.
  - `tm-spec-names-gone-item`: a public item that `ccting interface --diff` lists as removed is still named in a
    SPEC file after the change. One finding per line naming it, at that line.
  - **Params:** `spec_paths` (default `docs/spec/**/*.md`) and `adr_paths` (default `docs/adr/*.md`). An item is
    named when its name appears in backticks on the line, as `name` or `Owner::name`.
- **Left until `ccting interface` ships:** its output shape, so how an item's name and place are read, and the
  cases. The adapter WO is cut then, with these rules' cases written failing and passing.

## comments@1: the comment rules alone (ADR 0044)
- Every team catches a change that adds a comment, including a repository that takes no baseline set. Such a
  repository takes **comments@1** alone: `baseline = ["comments@1"]`. A rule file holding only `version = 1` and that
  line is a whole rule file.
- **The rules:** standard@2's ten comment rules, `tm-change-adds-comment-rust`, `-swift`, `-python`, `-javascript`,
  `-typescript`, `-go`, `-c` and `-cpp`, then `tm-change-adds-doc-comment-rust` and `-swift`, in that order. Each
  keeps its id, engine, kind, severity (`error`), `only_with_base`, paths, ast-grep rule, `enforces`, `leaves`,
  `what`, `fix` and cases exactly as standard@2 gives them (standard@2: the comment rule, above). So a finding, an
  override (the doc-comment opt-in included) or an exception reads the same whichever set gave the rule. comments@1
  holds no other rule.
- **With other sets:** comments@1 goes with standard@1 or any house version, since none of them holds a comment rule.
  With standard@2 each comment rule is in both sets, which is the Problem for an id two taken sets hold
  ("rule \"<id>\" is in both standard@2 and comments@1", fix "Take only one of the two sets."). standard@2 already
  carries the comment rules, so a file takes one set or the other.
- **Only with a base:** each rule is not applicable without `--base`, so a repository whose check runs without a base
  catches nothing. A repository that takes the set runs `cctao check --base <commit>` where it wants the catch.
- **Release:** a feature, so it ships in Tao 1.1.0 or the next 1.x.0 (global rule 17). It is frozen once released
  and gets its frozen-digest test then; standard@2 stays as released.
- **Cases:** `cctao baseline test` runs each rule's failing and passing case under comments@1, as under standard@2.
  One ZIT in the rules lane reads a rule file holding only `baseline = ["comments@1"]` and gets the ten rules in the
  order above with no Problem. A second ZIT takes standard@2 and comments@1 together and gets the Problem above for
  each of the ten ids.
- **WO-rules-comments-set (rules):** the set file under `crates/rules/baseline/comments/1/`, its loading by name, and
  the two ZITs. Whether the set's files copy standard@2's ast-grep rules and cases or read the same ones is the rules
  lead's call, as long as standard@2's released files and digest do not change.

## standard@3 and comments@2: Jin's level line (ADR 0051)
- **Why new versions:** a test file carries Jin's level line, which Jin reads on its first lines:
  Python `# codechi:test <level>`; `// codechi:test <level>` in Rust, Swift, Go, C, C++, JavaScript and TypeScript.
  standard@2's and comments@1's comment rules find that line as an added comment, so a new test file cannot pass both
  `cctao check --base` and Jin. Both sets are released (standard@2 in v1.0.0, comments@1 in v1.1.0) and frozen (What
  the baseline is), so the line is allowed in their next versions.
- **standard@3** is standard@2 with one change: each `tm-change-adds-comment-*` rule also allows, as a tool
  directive, a comment whose text begins `codechi:test`. Everything else is as standard@2 gives it: the 63 rules in
  their order, ids, engine, kind, severity, `only_with_base`, paths, `enforces`, `leaves`, `what`, `fix`, the
  doc-comment rules and their opt-in. **comments@2** is comments@1 with the same change: its ten rules exactly as
  standard@3 gives them. Both were published on develop and installed on 2026-12-18 (fast fix 3a46e630), so they are
  frozen as published.
- **With other sets:** as for comments@1, an id two taken sets hold is the Problem, so a rule file takes one of
  standard@2, standard@3, comments@1 and comments@2.
- **The released versions stay:** standard@2 and comments@1 do not change, and cctao keeps both. Their frozen-digest
  tests, due at their release (above), are written now; standard@3's and comments@2's are written when they are
  released.
- **Cases:** each `tm-change-adds-comment-*` rule's passing case under standard@3 and comments@2 also adds the level
  line, in that language's form, as the file's first line. standard@2's and comments@1's cases do not change.
- **Release:** a feature, so the next 1.x.0 (global rule 17). Frozen once released.
- **Who takes it:** Tao's own rule file moves from standard@2 to standard@3 once the installed cctao carries it.
  Other teams' rule files are theirs: each moves one word (standard@2 to standard@3, or comments@1 to comments@2).
- **WO-rules-codechi-directive (rules):** the set files under `crates/rules/baseline/standard/3/` and
  `crates/rules/baseline/comments/2/`, their loading by name, the frozen-digest tests for standard@2 and comments@1,
  and three ZITs: a rule file taking only standard@3 gets its 63 rules with no Problem; one taking only comments@2
  gets its ten; one taking both gets the Problem for each of the ten ids. Copying or sharing the files is the rules
  lead's call, as long as released files and digests do not change.

## standard@4 and comments@3: rules about form warn (ADR 0060)
- **Why new versions:** a rule about form warns and counts; it never refuses (house rule 3, Bob 2026-12-18). The
  comment rules are about form. standard@3 and comments@2 went out at `error` with the fast fix on 2026-12-18, and
  teams run them, so they are frozen (What the baseline is) and the change goes in their next versions.
- **standard@4** is standard@3 with one change: **the ten comment rules** (`tm-change-adds-comment-*` and
  `tm-change-adds-doc-comment-*`) **are warnings** (`severity = "warning"`). Each finding is still reported and
  counted, so a team sees every comment a change adds. Everything else is as standard@3 gives it, the `codechi:test`
  directive included. **comments@3** is comments@2 with the same change: its ten rules exactly as standard@4 gives
  them.
- **No other rule is about form.** standard@4's other 53 rules are standard@1's and are warnings already. The house
  sets' errors (stored Bool, own-kit fakes and the rest the skills call blocking) judge a design, not a form, and keep
  their severity.
- **With other sets:** an id two taken sets hold is the Problem, so a rule file takes one of standard@2, standard@3,
  standard@4, comments@1, comments@2 and comments@3.
- **The released versions stay:** standard@2, standard@3, comments@1 and comments@2 do not change. standard@3's and
  comments@2's frozen-digest tests are written now; standard@4's and comments@3's when they are released.
- **Cases:** as standard@3's and comments@2's; each comment rule's failing case gives a warning, not an error.
- **Release:** the next 1.x.0 (global rule 17), not a fast fix. Frozen once released.
- **Who takes it:** standard@4 and comments@3 are for other people's code (upstream PR clones, vendored or
  third-party code), where a new comment only warns; codegraph's upstream-prs clones are the first. In-house rule
  files, Tao's own included, stay on a set with the comment rules at error (standard@3 or comments@2), since in our
  own code a change that adds a comment is an error.
- **WO-rules-form-rules-warn (rules):** the set files under `crates/rules/baseline/standard/4/` and
  `crates/rules/baseline/comments/3/`, their loading by name, the frozen-digest tests for standard@3 and comments@2,
  and three ZITs as for standard@3: only standard@4 gives 63 rules with no Problem and the ten comment rules as
  warnings; only comments@3 gives its ten as warnings; both together give the Problem for each of the ten ids.

## standard@5, standard@6, comments@4 and comments@5: Swift's build directives (ADR 0083)
- **Why new versions:**
  - SwiftPM requires `// swift-tools-version:` on the first line of `Package.swift` (and of each
    `Package@swift-<version>.swift`). A change that adds or touches that line gets a comment finding it cannot fix.
    Apple's swift-format reads `// swift-format-ignore` and `// swift-format-ignore-file` the same way.
  - The Swift rule's list of tool directives holds `swiftlint:`, `swiftformat:` and `codechi:test`, and no
    other. Its `leaves` says an unlisted directive is reported until a later version lists it.
  - standard@3 and comments@2 are released, and standard@4 and comments@3 ship in 1.2.0. All four are frozen (What
    the baseline is), so both lines get next versions:
    - the in-house line, with the comment rules at `error`;
    - the line for other people's code, with them at `warning`.
- **The change:** `tm-change-adds-comment-swift` also allows, as a tool directive, a comment whose text begins
  `swift-tools-version:` or `swift-format-ignore`, with or without space after the `//`. Everything else is as the
  source version gives it: the 63 rules in their order, ids, engine, kind, severity, `only_with_base`, paths,
  `enforces`, `leaves`, `what`, `fix`, the `codechi:test` directive and the doc-comment rules with their opt-in.
  The other nine comment rules do not change.
- **The four versions:**
  - **standard@5** is standard@3 with the change. Its comment rules are at `error`.
  - **standard@6** is standard@4 with the change. Its comment rules are at `warning`.
  - **comments@4** is comments@2 with the change. Its ten rules are exactly as standard@5 gives them.
  - **comments@5** is comments@3 with the change. Its ten rules are exactly as standard@6 gives them.
- **With other sets:** an id two taken sets hold is the Problem, so a rule file takes one of standard@2 to
  standard@6 and comments@1 to comments@5.
- **The released versions stay:** standard@2, standard@3, standard@4, comments@1, comments@2 and comments@3 do not
  change. standard@4's and comments@3's frozen-digest tests are due at their release, as before. The four new
  versions get theirs when they are released.
- **Cases:** `tm-change-adds-comment-swift`'s passing case under the four new versions also has a
  `// swift-tools-version:5.9` first line, in a `Package.swift`, and a `// swift-format-ignore` line. Its failing
  case does not change. The other rules' cases are their source version's.
- **Release:** new set versions are a feature, so they ship in the next 1.x.0 after 1.2.0 (global rule 17). Each
  version is frozen once released.
- **Who takes it:** in-house rule files move from standard@3 to standard@5, or from comments@2 to comments@4. Rule
  files for other people's code move from standard@4 to standard@6, or from comments@3 to comments@5. Each move
  changes one word, and each team's rule file is its own to change.
- **WO-rules-swift-directives (rules):**
  - the set files under `crates/rules/baseline/standard/5/`, `standard/6/`, `comments/4/` and `comments/5/`, and
    their loading by name;
  - three ZITs:
    - each new set taken alone gives its rules with no Problem;
    - each of the four pairs of standard@5 or standard@6 with comments@4 or comments@5 gives the Problem for each of
      the ten ids;
    - a real ast-grep run of the Swift rule's passing case shows both directives allowed.
  - `swift-format-ignore` is not a suppression here: `tm-swift-suppression` does not read it, so no suppression
    finding comes from it.
  - Copying or sharing the files is the rules lead's call, as long as the released files and digests do not change.

## paths@1: hardcoded paths warn (ADR 0069, ADR 0073)
- **Why:** a string in code that names one machine's home folder, our checkout folder or the team's tools works
  only on that machine and leaks our layout into code others run. Bob (2026-12-21, creator #11077) asked for a
  warn-only set that flags such strings, on by default in our repositories, with tests left out.
- **The set:** **paths@1**, a set of its own, so any rule file takes it beside standard, house or comments
  (`baseline = ["standard@3", "paths@1"]`). It shares no id with another set, so it never makes the two-sets Problem.
- **The rules,** one per language that has an ast-grep rule in standard@1: `tm-paths-hardcoded-rust`, `-swift`,
  `-python`, `-javascript`, `-typescript`, `-go`, `-c` and `-cpp`, with the paths of that language's
  `tm-*-suppression` rule (Python: `**/*.py` and `**/*.pyi`). Each is `engine = "ast-grep"`, `kind = "quality"`,
  **`severity = "warning"`**, **`only_with_base = true`** (Bob, 2026-12-21 23:35, creator #11276: "report only
  matches the change adds"). Under `--base` each reports only the strings a change adds, as the comparison keeps
  them (SPEC-report WO-report-3); without `--base` each is not applicable, with the why "reports only what a change
  adds; run with --base", so the strings already in a repository are never reported and none is cleaned up because
  of the set. A warning never refuses.
- **What it finds:** a string literal node (raw strings, and template or interpolated strings, included) whose text
  holds any of:
  - `/Users/` or `/home/` followed by a name: one or more characters, none of them a slash, a quote, white space,
    `{`, `$`, `\`, `(` or `%` (`/Users/bob/devlop/tao`, `/home/ci`). So an interpolated name (Rust `format!`'s
    `{}`, a Python f-string's `{x}` or `%s`, Swift's `\(x)`, JavaScript's `${x}`) is not a name: that path is built
    at run time;
  - `~/devlop/`;
  - `codeteam-jj`, which `team-codeteam-jj` holds too.
  Only string literals are read. A comment, a doc comment, a Python docstring (an expression statement holding only a
  string), an identifier, a config file (TOML, YAML, JSON) or a shell script is never found by this set.
- **Tests are left out by each rule's `exclude`,** in the set:
  - every language: `**/tests/**`, `**/test/**`, `**/fixtures/**`, `**/testdata/**`;
  - Rust `**/*_tests.rs`; Python `**/test_*.py`, `**/*_test.py`, `**/conftest.py`; Swift `**/*Tests/**`; Go
    `**/*_test.go`; JavaScript and TypeScript `**/*.test.*`, `**/*.spec.*`, `**/__tests__/**`.
  An `[[override]]` `exclude` replaces the rule's exclude (SPEC-rules, overrides), so a repository that adds a folder
  of its own repeats the set's globs beside it.
- `what`: "this string names a path on one machine or a team tool". `fix`: "Take the path from the environment, the
  configuration or the home folder at run time, and a tool's name from configuration."
- `enforces`: the practice that code runs on any machine (Bob, 2026-12-21, creator #11077).
- `leaves`: a path built from pieces at run time; a path in a comment, a config file or a shell script (a repository
  that wants those writes its own `ripgrep` rule, SPEC-text-and-change-rules, WO-engines-ripgrep); a Windows home
  path (`C:\Users\<name>`); `$HOME` or `%USERPROFILE%` spelled in a string; test code outside the excluded paths, such
  as a Rust `#[cfg(test)]` module inside a code file; a string ast-grep does not read as a literal (a Rust `concat!`
  of pieces, a C string split across lines by the preprocessor).
- **Cases:** a failing case gives exactly one finding (SPEC-baseline, Cases), so each rule's failing case holds one
  string with one pattern, the four patterns spread over the eight rules: Rust and JavaScript a `/Users/<name>` path,
  Swift and TypeScript a `/home/<name>` path, Python and Go `~/devlop/`, C and C++ `codeteam-jj`. Each rule's
  passing case holds all four patterns in a comment, a string with none of them, a string with an interpolated name
  (as above), and, in a file under an excluded test path, a string with a pattern; Python's also a docstring holding
  one.
- **Release:** a feature, so the next 1.x.0 (global rule 17). Frozen once released, with its frozen-digest test then.
- **Who takes it:** our own rule files, Tao's included, take paths@1 beside the set they hold, once the installed
  cctao carries it. Tao's `tao.toml` also leaves out the sets' cases (`crates/rules/baseline/**`) for each paths@1
  rule that finds one, as it does for standard (The work orders, Tao's own rule file), its override repeating the
  set's test globs. Other teams' rule files are theirs: each adds one word.
- **WO-rules-paths-set (rules):** the set files under `crates/rules/baseline/paths/1/`, its loading by name, the
  cases, and a ZIT: a rule file taking only paths@1 gets its eight rules, all warnings, with no Problem; one taking
  standard@3 and paths@1 gets 71 rules with no Problem.
- **WO-orc-tao-toml-paths (orc):** `tao.toml` adds `"paths@1"` once the installed cctao carries the set.

## The work orders
- **WO-rules-baseline-sets:** the `baseline` key, set loading from embedded files, `tm-` ids and retirement,
  `[[override]]`, the `enforces`, `leaves` and `only_with_base` keys, required params, and the Problems for each.
  ZUT per Problem.
- **WO-rules-expires:** `expires` on exceptions, judged against a date passed in (no clock in the ZUT; report's
  `build_report` keeps its signature and reads today's UTC day itself, and its inner function takes the date), and
  the dates added to existing exceptions in our own rule files.
- **WO-engines-embedded-rules:** an ast-grep rule whose YAML comes from an embedded set (written to a temporary file as
  today's params path does), and thresholds as params.
- **WO-report-baseline:** `not_applicable`, `covers_nothing`, `expired`, `date`, silenced per rule, engine versions,
  in the JSON shapes below.

## The report's new JSON (every key always present; a list is `[]` when empty; lists in rule-file order)
- `covers_nothing`: `[{"rule": "<id>", "engine": "<engine>"}]` (set for tool-check).
- `not_applicable`: `[{"rule": "<id>", "engine": "<engine>", "why": "<text>"}]`; `why` is engines' text passed
  through as given: "its paths match no file in the rule file's folder" (set when untracked files began to count),
  "no file its engine checks", or the text naming the required param not given.
- `expired`: `[{"rule": "<id>", "path": "<path>", "what": "<text or null>", "expires": "YYYY-MM-DD", "reason":
  "<text>", "approved": "<text>"}]`, the exception's own fields, in rule-file order of the exceptions.
- `date`: `"YYYY-MM-DD"`, the UTC day expiry was judged.
- `silenced_by_rule`: `[{"rule": "<id>", "count": n}]`, rules with at least one silenced finding.
- `engines`: `[{"engine": "<engine>", "version": "<text or null>"}]`, one per engine that ran, in first-use order;
  null when the version could not be read.
- `counts` gains `not_applicable`, `covers_nothing` and `expired`, each the length of its list.
- **WO-cli-baseline:** `cctao baseline test`, `cctao rules --loosened`, exit 6 for covers-nothing (after 3 in
  precedence, so 1, 5, 3, 4, 6, 0), the help and the JSON shapes. Exit 6 waited on codeteam-jj's tool-check order,
  since tool-check read an unknown code as "could not run"; that wait is met: tool-check's exit 6 shipped in
  codeteam-jj main f8e452a1 (fc90a442; 2026-11-20). Done 10 in make accept: a throwaway repository taking the
  baseline reports a file that breaks a baseline rule; `cctao baseline test` holds for every rule; one case each for an
  expired exception, a suppression in the code, a rule whose paths match no file, a loosened rule file, and two rules
  sharing one engine run.
- **WO-engines-change-counts** (for `tm-house-test-ratio`): a `git` entry (rules gains `Engine::Git`, named
  `git`, by an expand step as wave 1's engines were). It is available when git is on PATH and is not available
  without a base, the why being the only_with_base one. cli hands engines the base commit (today only report sees
  it). The counts come from the change engines reads through ccvcslib (`change_of`); the params are `max_ratio` (a number from
  0.1 to 100), `floor` (a whole number from 0 to 100000) and `test_paths` (globs); anything else fails the rule.
  The git entry's second check, `co_change` (a change that touches `changed` must touch `with` too), is
  SPEC-scripted-checks, WO-engines-co-change.
- **WO-engines-ast-grep-count** (for `tm-house-test-setup-heavier`): the ast-grep entry gains a count mode,
  set by the rule's params (`count = "setup-vs-tests"`, `shared_setup` globs), that reads match ranges from
  ast-grep's JSON as described above. It is the adapter's only arithmetic on engine output, and it parses no source.
- **WO-rules-standard-1 and WO-rules-house-1:** the set contents above, each rule with its cases, `enforces` and
  `leaves`; they land when `cctao baseline test` holds for every rule in them. As built: both sets land in
  one rules squash once standard@1 holds in full. house@1 is marked not ready, so a rule file that takes it gets a
  load Problem, until every house rule holds; then it is marked ready. A case whose rule needs a repository param
  (`entity_types`, `own_package`) needs params of its own, which is a later rules expand and then cli. Until then
  `cctao baseline test` reports such a rule's cases as not applicable, which is not "holds", so house@1 stays not
  ready.
- **Tao's own rule file** takes `standard@1` (orc), the first repository to take the baseline. Its
  findings in our code are fixed forward in the owning zones. The sets' own cases (`crates/rules/baseline/**`) break
  their rules on purpose and are frozen, so they are not code under check: orc's rule file leaves them out with an
  `[[override]]` `exclude` for each rule that finds one.

## The comments that stay
- The list of comments that stay is now Bob's (the comments skill, 2026-12-11), and the rule that enforces it is
  standard@2's comment rule (above). pstack's four comment rows (note 16, 4.1 to 4.4) are not built apart from it.

## Not chosen
- **A baseline file a repository copies in:** copies drift and their ids get reused; a named, versioned set does not.
- **One unversioned set that grows:** a new rule would change every repository's results on upgrade.
- **An end date in local time, or a time of day:** a day in UTC is the same for every caller.
- **Exit 6 above 3:** an engine missing hides a rule's result; a rule covering nothing is a smaller fault in the rule
  file, so it ranks below.
- **paths@1 on ripgrep:** ripgrep reads every line, so comments, docs and config files would be found as well;
  Bob asked for string literals, and a comment is already the comment rules' finding.
- **paths@1 on every string already in the code:** Bob ruled for what a change adds (ADR 0073), so a repository's
  existing strings bring no warnings and no clean-up.
- **Hardcoded paths as a house version:** house@3 is held for the spec-follows-surface rules (ADR 0043), and a set
  of its own goes beside any other set without an id clash.
- **Reporting every suppression as an error:** the house rules say the exception's home is the rule file, but a
  suppression with a reason is a finding to move, not a broken build.
