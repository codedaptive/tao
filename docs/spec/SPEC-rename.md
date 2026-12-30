# SPEC rename: Temperare becomes Code Chi Tao, `cctao` (2026-11-27)

Governed by: PLAN-finish-tao-2026-11-25.md step 5 ("the same way as Jin": PLAN-finish-jin-2026-11-25.md steps 2 and
3) and CHARTER-tao.md (the binary `cctao`, the rule file `tao.toml`). Milestone: step 5. The Jin plan: one rename,
"the tools change as they land"; second names "will confuse the agents and the debuging". Tensile's rename, followed
here where it applies: tensile 2adbad9c (root), 7d29ab59 (cli), 6c702792 (receipts).

The other specs name `cctao` and `tao.toml` throughout; where one still says `tm`, `temperare` or `temperare.toml`,
it is history, a literal the code keeps (the `tm-` baseline ids, the mission's file name) or a path that is never
touched, as the kept list below says.

## What changes
| Today | After | Where |
|---|---|---|
| the binary `temperare`, and `tm` (install's symlink) | `cctao`, one name, no link | cli `Cargo.toml` `[[bin]] name`; install |
| `temperare.toml`, the default rule file at the git top | `tao.toml`; no fallback to the old name, and no hint naming it | cli `discover_rule_file`; every message and fix that names the default |
| `~/.local/state/temperare/` (`savings.jsonl`, `telemetry/<root>.jsonl`, `installed`) | `~/.local/state/cctao/`, same files | cli `home_files`, install paths |
| `~/.config/temperare/config.toml` | `~/.config/cctao/config.toml`, same key | cli `savings_line_on` |
| `--version`: `temperare <ver> (<commit>)` | `cctao <ver> (<commit>)` | cli `version_text` |
| help: `tm …` usage lines and the two-names line | `cctao …` lines; the line "temperare is the program; tm answers…" is removed | cli `USAGE` |
| stderr prefix `tm: ` | `cctao: ` | cli |
| the tokens-saved tag `[temperare]` and its ask ("total temperare tokens saved… your temperare calls… 🌱 temperare saved ~N tokens this turn") | `[cctao]`, and `cctao` in each of the three places in the ask | cli `tokens_saved_line`, `SKILL_TEXT` |
| the skill: `skills/temperare/SKILL.md`, `name: temperare`, text naming `temperare` and `tm` | `skills/cctao/SKILL.md`, `name: cctao`, text naming `cctao` and `tao.toml`; the short-name line is removed | cli `harness_skill_file`, `SKILL_TEXT` |
| `tm` and `temperare` in printed whys, fixes and `next:` lines (`Run tm inside a git repository…`, `temperare's list of hadolint codes`, `tm cannot read it`) | `cctao` | cli, engines, rules |
| names tm gives what it writes: `tm-baseline-*`, `tm-dart-probe-*`, `tm-<stem>-*`, `tm-periphery-*` (temporary folders), `tm.neon`, `tm.markdownlint-cli2.cjs`, the case repositories' committer `tm <tm@localhost>` | `cctao-…`, `cctao.neon`, `cctao.markdownlint-cli2.cjs`, `cctao <cctao@localhost>` | cli `baseline_world_real`; engines `temp_dir_write`, `temp_file_write`, `probe_dir`, `scratch_dir`, `run_phpstan`, `tm_options` |
| build-time names `TEMPERARE_COMMIT`, `TEMPERARE_CHECKOUT`; test-only `TEMPERARE_*_CHILD` | `CCTAO_COMMIT`, `CCTAO_CHECKOUT`, `CCTAO_*_CHILD` | cli `build.rs` and tests |
| the product's name in prose: Temperare | Code Chi Tao at a document's first mention, then Tao; the command is `cctao` | README, docs/, llms.txt, CONTRIBUTING, SECURITY, AI_START_HERE, CLAUDE.md, comments |
| scripts: `tm-accept-parts.*`, the Windows folder `<home>\tm-ci\<short>` | `cctao-accept-parts.*`, `<home>\tao-ci\<short>` (Jin: `jin-ci`) | orc `scripts/` |
| file and test names holding `tm` (`tm_owner.rs`, `tm_options.rs`, `cli_tm.rs`, `tm.rs`, `tm_lines.rs`, `tm_path_*.rs`, `on_tm_path.rs`, `check_saw_tm.rs`) | renamed to `cctao`, or deleted with the code they serve (below) | cli, engines |

The JSON of every command, the exit codes, the rule file's format (`version = 1`), the telemetry line (`format` 1, its
`version` value "`<ver> (<commit>)`", which names no program) and the savings log's lines do not change. A caller's
whole switch is the program's name, the rule file's name and the state folder's name.

## What is kept, and why (the only hits the leftover search may return)
1. **Baseline rule ids, `tm-…`.** An id is the key that every repository's `[[override]]` and
   `[[exception]]` names (temperare's own file has 18 overrides by id), standard@1 and house@1 are frozen by digest
   (standard_1_tests.rs:134, house_1_tests.rs:146), and an id is never reused (SPEC-baseline, Ids). So the `tm-`
   prefix stays, with everything built from it: the `.yml` and case-folder names under `crates/rules/baseline/`, the
   reservation of `tm-` for baseline ids (rules `read_rule.rs`, `load_set.rs`; report `out_of_play.rs`
   `BASELINE_PREFIX`) and its problem text. Jin kept its hashed header for the same reason, committed data that
   depends on it, though Jin's appears in no output and these ids do. Whether a later set version carries new ids is
   held for Bob.
2. **Text inside the frozen sets:** `house/1/set.toml:7` and `:10` (comments) and `standard/1/set.toml:173` (a rule's
   `leaves`) say `tm`, and a change would break their digest. house@2 was not released yet at the rename, so its
   `set.toml:8` and `:11` comments were changed before its digest was pinned.
3. **"Temperare" in a script setting and in recorded output** (Jin kept `TENSILE_REPO`): `TEMPERARE_REPO` in
   `scripts/windows_run.sh`, and the old team folder (`team-temperare`) in the engine output recorded from real runs
   under `crates/engines/src/periphery/fixtures/` and the test that reads it, with the capture names recorded from
   real runs in other engines' fixtures. The repository is not kept: renaming it was not in step 5, it has been
   `codedaptive/tao` since, and every document that names it or clones it says `codedaptive/tao` and `cd tao`.
4. **The mission's file name**, `MISSION-temperare-2026-11-16.md`, where a comment or document cites it.
5. **`CHANGELOG.md`'s entries for released versions:** they record what those versions were.
6. **The workspace crates' names** (`cli`, `rules`, `engines`, `report`, `procio`): no caller
   sees them; only the binary's name changes.
7. **Until the sitting, the repository's own rule file** at the top (`temperare.toml`) and the comments that name it:
   it is renamed as the sitting's first move (see Order). Done: develop e2e29c6 renamed it `tao.toml` with only its
   leading comment changed, and README and CONTRIBUTING now name `tao.toml`.
   The old name stays in `CHANGELOG.md:22` (kept 5) and in `discover_rule_file_tests.rs:40`, the test row below that
   proves there is no fallback.
8. **PMD's suppression marker, `TM-NOPMD-OFF`** (`pmd_entry.rs:9`, `:11`): an option value passed to PMD
   so a `// NOPMD` comment hides nothing. It appears in no output, and the leftover search does not match it.

The search, run by each lead over its walls before its squash and by Orc over the whole repository before the
batch goes up (Jin step 2: "search the repository … before squashing"), is a search, not a check anyone adds:
`git grep -n -i -P '(?<![-\w])(tm|temperare)(?![-\w])'`, plus `git grep -n -E '"tm[-.]|tm-ci|tm-accept'` for
the names tm writes. Every hit is in the list above or is fixed. Kong reads the kept hits against this list.

## Install and uninstall
- `cctao install [--no-place] [--target claude,codex,cursor] [--mode skill] [--location local] [-y]` copies the
  binary to `~/.local/bin/cctao` and writes its record to `~/.local/state/cctao/installed`, as today under the new
  names. It makes no link. `--short-name` is gone: given, it is an unknown flag (exit 2), as any other.
- Deleted with their tests, since nothing will call them (global rule 1): the link step, the clash check for a `tm`
  on PATH (`tm_owner.rs`), `--short-name`, the link entries of the record and their removal, and the off-unix "no tm
  link" note. The check that keeps a file at `~/.local/bin/cctao` that install did not place stays.
- `cctao uninstall` removes what its own record names (the binary and the skill files) and nothing else. It never
  touches `~/.local/bin/tm`, `~/.local/bin/temperare`, a `skills/temperare/` folder or `~/.local/state/temperare/`.
  No link to `cctao` can exist, since nothing makes one, so uninstall looks for none.
- The old install is the old binary's: its own `temperare uninstall` removes what its record names (the binary, the
  `tm` link, each skill file). Creator runs it once codeteam-jj's first landing on `cctao` is green; until then the
  plan has creator move `tm` off PATH without deleting it. Between the install of `cctao` and that removal a harness
  holds both skills, and the old one names a program that is off PATH; creator may move the old skill folders aside
  with `tm`.
- Windows: unchanged by the rename. Install had no Windows form then; milestone tao 10 gives it one: `cctao.exe` in
  `%USERPROFILE%\.local\bin`, and the PATH note (SPEC-platforms, ADR 0010).

## The state and config folders
- `cctao` writes `~/.local/state/cctao/`. The rename table records the config path at the rename. From 1.3.x,
  `~/.code-chi/cctao.toml` takes precedence over `~/.config/cctao/config.toml` (SPEC-cli, Home config).
  `cctao` never reads, moves or deletes anything under the old `temperare` folders: tm never read the savings log
  or the telemetry files, so nothing is lost to the program, and the old files stay where they are.
- On this Mac today (2026-11-27): `~/.config/temperare/` does not exist, and `~/.local/state/temperare/` holds
  `installed` and `savings.jsonl` (no telemetry: the installed 0.4.0 predates it). codeteam-jj's deck reads the last
  seven days of `<state>/temperare/savings.jsonl` (`deck/read_savings.py`); creator may move that file into
  `~/.local/state/cctao/` at the sitting to keep the deck's history, a move by hand that no code makes.

## Environment and messages
- No `TEMPERARE_*` name is read at run time. The build-time pair and the test-only names are renamed (table).
  `TEMPERARE_REPO` is a setting of `scripts/windows_run.sh` naming the repository, and stays (kept 3).
- Every printed line that names the default rule file names `tao.toml`: discover_rule_file's problem and fix
  ("Write tao.toml at the top of the repository, or pass --rules <path>."), the help's rule-file line, the skill.
  A message that shows the rule file's own path (`--rules` given, the `(at <rev>)` label, the `next:` lines'
  `<rule file>`) shows whatever path it is.
- `cctao rules --loosened --base <rev>` reads the rule file by its own name at the base, so a base from before the
  repository renamed its file has no `tao.toml` and gives exit 2 with "no rule file tao.toml at base '<rev>'"
  (read_base_rule_file.rs, as today). A stated limit, the same for any rename of a rule file; tool-check runs
  `check --base`, which reads no rule file at the base.

## Order: the repository's own rule file, and the sitting
- Until codeteam-jj's switch, every temperare landing's zone check runs the installed `tm` (0.4.0) through
  tool-check with `--rules temperare.toml`: `[land] check_rules`, default `RULES_FILE = "temperare.toml"`
  (codeteam-jj `cmd_tool_check.py:15`, `:46`, `:51`), and a missing file is "could not run". The zone guard's
  `root_files` for team temperare names `temperare.toml` too. Both are codeteam-jj's.
- So everything of the rename but our own root file lands on develop first, held untagged (plan 5.1). Nothing runs
  the develop binary on this repository by its default: tool-check passes `--rules`, and every test writes its own
  rule file in a folder it made.
- My recommendation for the sitting, which Orc calls: (1) the orc landing that renames the root `temperare.toml` to
  `tao.toml`, its leading comment and the docs that name it, with codeteam-jj setting team temperare's `check_rules`
  and `root_files` to `tao.toml` in the same moment; the installed 0.4.0 reads `tao.toml` through `--rules` as well
  as any path, so this step needs no `cctao`; (2) the Backporter moves develop to main and tags the next version
  (v0.5.0 after v0.4.0), its release commit setting the workspace version as it did for 0.4.0, so the tagged tree
  answers `cctao 0.5.0 (<commit>)` and holds no leftover; (3) creator installs `cctao` and moves `tm` off PATH; (4)
  codeteam-jj lands the rest of its switch; (5) the first orc landing on `cctao`: `tao.toml` takes house@2
  (SPEC-selfcheck WO-orc-selfcheck-2). Then rules pins house@2's digest as released, as house@1's and standard@1's
  are (SPEC-baseline: a released version is frozen).
- If codeteam-jj would rather flip everything at once, the alternative is to rename the root file after its switch,
  which leaves `temperare.toml` in the tagged tree until the next release. Orc and codeteam-jj settle which.
- As run (2026-11-27): codeteam-jj published its S1 first (codeteam main 262bcbf1: tool-check defaults to
  `tao.toml`, `root_files` names it), then (1) landed alone (develop e2e29c6); (2) v0.5.0 is tagged on
  main e96376b, from candidate 8aa099a on the Mac's `make accept` (103/0) and Kong's CLEAR, with the Windows run not
  made (see Done); (3) creator placed `cctao` 0.5.0 with `tm` kept on PATH until codeteam-jj's S3 (`find_tool("cctao")`, the
  deck, its docs) has landed, since tool-check runs `tm` until then; (4) is S3. rules pinned house@2's digest
  (house-2-frozen, develop a7bab18) before (5): the release freezes the version, so the pin does not wait for `tao.toml`
  to take it. (5) waits for S3, since tool-check must run `cctao`.

## For codeteam-jj's held switch (plan 5.2; theirs to write, listed so nothing is missed)
- The program: `cctao` for `tm` (`land_v55/tm_check_run.py` `find_tool("tm")`, the timeout name, messages).
- The rule file: `tao.toml` for every `check_rules`, `rules_file` and `root_files` entry, and each tool repository's
  own `temperare.toml` renamed (on 2026-11-27 codeteam-jj, tensile, ccvcslib, mortar and tessera each hold one at
  the top of develop or the checkout; the manifests say whether any other does).
- The deck: `<state>/cctao/savings.jsonl` for `<state>/temperare/savings.jsonl` (`deck/read_savings.py`,
  `INTERFACE.md:44`, `:188`).
- Unchanged for them: `check --json`'s object, `exit`, `next`, the exit codes and `--base`.
- Before the sitting, each of those rule files must read clean under the release: copy it into a scratch folder
  (nothing is run against a team's repository) and run the develop build's `cctao rules --rules <copy>`; exit 0 is
  needed. Known now: mortar's file has two exceptions without `expires`, which the release refuses (exit 2), and
  codeteam-jj's file moves to house@2 only with the release (SPEC-baseline, Who takes it).

## Lanes
- **cli:** the binary, discovery, folders, version, help, stderr prefix, savings tag and ask, skill, install and
  uninstall as above, its messages, `build.rs`, its tests and test names; `baseline_world_real`'s temp folder and
  committer.
- **engines:** every printed why and fix naming `tm` or `temperare`, the temp folder and file names, the option file
  names, and its comments.
- **rules:** `rule_file_read.rs`'s fix, house@2's two `set.toml` comments, its comments and tests. The `tm-` ids and
  their reservation stay (kept 1).
- **procio:** two comments (`cmd.rs:12`, `which.rs:33`).
- **report:** nothing; its `tm-` prefix stays.
- **orc:** the workspace `Cargo.toml` comment, `Makefile`, `scripts/accept.sh` and `scripts/windows_run.sh`; the
  root rule file at the sitting; the docs (the designer's request folder, worded from the code that landed).
- The lanes land together, in one batch (global rule 13): every crate is touched and they share the strings in
  tests.

## Tests (rule 11)
- The existing tests, with the new names; the tests of the deleted install code go with it. Added rows only where
  nothing covers a change: `install --short-name` is an unknown flag (exit 2); install places no link; the binary's
  `--version` line begins `cctao `; discovery finds `tao.toml` and not `temperare.toml` (a repository holding only
  `temperare.toml` is exit 2 with the new fix).
- Proof, as Jin's: `make accept` green at the rename commit with the Windows run, and the leftover search clean but
  for the kept list.

## Done
- Part 1, on develop untagged: the batch has landed, `make accept` is green with the Windows run at its commit, and
  the leftover search returns only the kept list (7 included, until the sitting). The Windows run is no longer part
  of it: the Windows run on gammaAI is a convenience, not a release gate; it is not waited for, and is run later
  when gammaAI answers. The same held for the later releases up to v0.6.0. While `make accept` made the Windows run,
  it exited 3 when the run could not be made, and the release step read a Windows-only NOT RUN as a note. It makes
  no Windows run now, and no release waits for a Windows or Linux run (SPEC-platforms, Release).
- The step: `which tm` and `which temperare` find nothing on this Mac; `cctao --version`
  answers `cctao <the tagged version> (<commit>)`; codeteam-jj's switch has landed and one codeteam-jj landing has
  run its check through `cctao` and `tao.toml`; the repository's own file is `tao.toml`.

## Not chosen
- A fallback that reads `temperare.toml` when `tao.toml` is missing, or a hint naming the old file: a second name,
  which Bob ruled out; Jin has "no alias, no fallback" (tensile 6c702792).
- Moving the old state files in code: the program never reads them, and the one consumer (the deck) can be served by
  one hand move at the sitting.
- New `tao-` baseline ids now: every repository's overrides and exceptions would move, and the frozen sets would
  need new versions, which step 5 does not ask for.
- An uninstall that also removes the old install: it would need the old names, a second name.
- A `--describe`: Tao has none today, and the plan names it only for the programs that print one.
