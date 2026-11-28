# SPEC engines (Designer-Temperare, 2026-11-17)

Governed by: MISSION-temperare-2026-11-16.md (What 2; Must match 3, 5, 6; Done 1, 3, 4; Open 1), slop facts
f899d3d1 and bdba30c3 (S-50, codeteam-jj: slop is one more adapter here). Depends on procio, rules and ccvcslib
(Tao plan step 2: every git question, engines-ccvcslib, develop ec9844e; the workspace pin is v0.2.0 since develop
da51f04). Every
third-party engine runs as a program through `procio::run`; none is linked. engines never applies exceptions, never
filters by base commit and never picks an exit code: that is report's and cli's.

## WO-engines-1: the outcome type and the entry point
- `rules::RuleOutcome` (WO-rules-7, S-14; one per rule run; engines builds it): `Findings(Vec<Finding>)` (possibly empty: the rule ran clean),
  `NotAvailable { rule, engine, why }` (program not on PATH, or a graph measure with no Tessera), and
  `Failed { rule, engine, code, stderr }` (the engine ran but its exit or output was not an answer: a crash,
  unparseable JSON). Neither of the last two is ever clean (mission 5).
- `run_rules(file: &RuleFile, repo: &Path, only: &[RelPath]) -> Vec<(rule id, RuleOutcome)>`, in rule-file order.
  `only` empty means the whole tree. Engines without a file list are run over the tree and their findings cut to
  `only`. An `only` entry names a file or a folder: a finding is kept when its path equals the entry or lies
  under it (WO-engines-7, S-27).
- Every finding: `path` relative to the rule file's folder; findings outside `Rule::applies` dropped; `rule`, `kind`,
  `severity`, `fix` from the rule; `owner` from `RuleFile::owner_for`; `what` the engine's message; `line` 1-based.
- `availability_in(engine: Engine, folder: &Path) -> Availability` (engines-eslint-local-bin, develop ec9844e; the
  one form since engines vsowpwnk, develop 36ae1a9, removed the PATH-only `availability`): `Available` or
  `NotAvailable { why }`, the same check `run_rules` uses and the same `why` as `RuleOutcome::NotAvailable`, for a
  rule file in `folder` (its canonical folder), with the same program the run uses: ESLint's
  `<folder>/node_modules/.bin/eslint` when that is a file, else PATH's; every other name, `node` included, on PATH.
  clippy needs both `cargo-clippy` and `clippy-driver`; the first missing name is the why. Nothing is run. cli asks
  it for the rule file's folder (`availability_at`, cli vwnwvtrw, develop 0f82d5f), so `tm rules` (S-17), the
  report's engines line and `tm check` give one answer; a folder that cannot be canonicalized is `NotAvailable`
  naming it, never a PATH-only answer.
- `entry_of(engine: Engine) -> &'static Entry` (crate root; engines-entry-total, develop ec9844e): the entry of
  `engine`, total, one arm per `Engine` variant. `entry_for` is gone (S-73 contract stage, engines vsowpwnk).
- An adapter may run its engine once for several rules of that engine (an optimisation, not a contract).

## WO-engines-2..6: one adapter each (each = a pure argument builder + a pure parser + `which` for availability)
| Engine | Program and arguments | `check` means | Finding from |
|---|---|---|---|
| clippy | `clippy-driver -W help` in the Cargo root (the toolchain's lints and lint groups), then `cargo clippy --all-targets --message-format=json --quiet -- --warn=<check> [--allow=<allow>...]` in the Cargo root holding the rule file folder (S-30, S-35) | a lint the running toolchain lists in `clippy-driver -W help` (`-` and `_` alike), e.g. `clippy::bool_comparison`, or `warnings` for every lint warning. A lint group is Failed before `cargo clippy` runs; so is a name the help does not list (unknown, renamed, a bare deprecated alias) and a `rustdoc::` lint, which clippy never runs (S-35). Help that cannot be read, or lists no group or no lint, is Failed. `clippy-driver` absent is NotAvailable | `compiler-message` records whose `code.code` equals `check` with `-` read as `_`, or for `warnings` every `level == warning` record with a `code`; primary span. An `E0602` or `renamed_and_removed_lints` message naming `check` as written or with `-` read as `_` is Failed |
| swiftlint | `swiftlint lint --reporter json --quiet --only-rule=<check> [--config=<config>]` (S-35) | rule identifier; `custom_rules` is Failed before running (S-35): `--only-rule=custom_rules` runs no custom rule, so the rule must name the custom rule's own identifier | each JSON object; `rule_id == check`. stderr "is not a valid rule identifier" is Failed, never clean. A file printed without the folder's leading `/private` (macOS) is placed in that form; a checked violation under the folder in neither form is Failed (S-35) |
| ruff | `ruff check --no-cache --output-format json --select=<check> [--config=<config>] .` (S-21, S-35) | ruff selector: a rule code or code prefix (`E711`, `E7`, `F`), `ALL`, or a comma list of these; any other part (a rule name or category) is Failed before running (S-35) | each JSON object whose `code` some part selects: `ALL`, or a non-empty part that is a prefix of `code`; `code: null` matches nothing. A stderr "has been remapped to" for a code `check` selects is Failed |
| ast-grep | `ast-grep scan --rule <file> --json=stream` | rule YAML file, relative to the rule file folder; may hold several `---` documents (one per language) | each JSON line |
| tessera | none yet (S-20 amends S-13) | slop measure name | none yet: NotAvailable |
- Non-zero exit with parseable output is an answer (linters exit 1 on findings). Exit with no parseable output is
  `Failed`.
- `config` is passed where the engine takes one; never copied.
- **params.allow into clippy (S-30, WO-engines-8):** `params = { allow = ["<lint>", ...] }`, each passed as
  `--allow=<lint>` after `--warn=<check>`, so it wins (S-35).
- **ast-grep check path (S-35, S-41):** a `check` path outside the rule file's folder (absolute, `..`, a symlink out)
  is Failed before reading. On Unix the YAML is opened part by part from `/` down through the rule file's folder
  without following any symlink, and what was opened is checked: a path that meets a symlink, or a part replaced by
  something that is not a folder, while it is opened is Failed; a folder on that walk that cannot be opened (a
  traverse-only ancestor) is Failed naming that folder; a rule YAML that is not a regular file (a FIFO, a folder) is
  Failed without blocking; a file unlinked while it was opened, or with more than one hard link (any second name,
  inside the folder too), is Failed (S-35, S-41, rule 12). Off Unix the YAML is read with the path checks only.
- **params into ast-grep (Done 3):** the rule YAML may contain `{{name}}`; the adapter writes a copy to a temp file
  with each `{{name}}` replaced: a list param by its items regex-escaped and joined by `|`, a string as written. An
  unknown `{{name}}` is `Failed`. The temp file is removed after the run.
- **tessera (S-20, amending S-13):** every tessera rule is `NotAvailable`, with or without `ts`: Tessera's CLI is
  `ts slop <path> [--base]` and defines no JSON record shape to read. The adapter and library mode (Tessera's
  standalone slop crate in process, graph measures NotAvailable) are a later WO, opened when Tessera defines both.
- clippy keeps the repository's own `target/` (S-21). It runs in the Cargo root holding the rule file folder but reads
  span paths against the workspace root (`cargo locate-project --workspace`), so a rule file inside a workspace
  member works (Coord-engines #98, Orc #101).
- **The files an engine checks are the files it checks by itself** (Designer-Tao 2026-11-28, Coord-engines #4480).
  Where cctao lists an engine's files (the run's checked files, the no-file case), the list is the engine's own
  default set at the version ENGINES.md names, never a narrower one. ruff's is `*.py`, `*.pyi`, `*.ipynb` and
  `pyproject.toml` (ruff's default `include`), so a ruff rule covers notebooks and a notebook-only folder is not
  no-file. The lead confirms the set with `ruff check --show-files` on a throwaway folder before coding it.

- Later adapters, each its own WO and a new `Engine` variant in rules (mission Fixed inputs, engines by language):
  Pylint (Python, deeper checks; not installed), OCLint and Clang-Tidy (Objective-C), golangci-lint (Go), the last
  two languages when there is code of ours to prove them on (mission default, kept). No formatter is an engine.

## Tests (rule 11)
- ZUT: every argument builder; every parser on captured engine output (real output captured once into fixtures);
  param templating; outcome on an absent program (given `which` = None). No engine runs in a ZUT.
- ZIT: each installed engine on files the test makes in a throwaway repository it removes (clippy on a tiny crate,
  no dependencies); a test whose engine is not installed asserts NotAvailable, never skips silently.
