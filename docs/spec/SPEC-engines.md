# SPEC engines (2026-11-17)

Governed by: MISSION-temperare-2026-11-16.md (What 2; Must match 3, 5, 6; Done 1, 3, 4; Open 1); slop is one more
adapter here. Depends on procio, rules and ccvcslib (Tao plan step 2: every git question, engines-ccvcslib, develop
ec9844e; the workspace pin is v0.6.2 since develop d932f45). Every third-party engine runs as a program through
`procio::run`; none is linked. engines never applies exceptions, never filters by base commit and never picks an
exit code: that is report's and cli's.

## WO-engines-1: the outcome type and the entry point
- `rules::RuleOutcome` (WO-rules-7; one per rule run; engines builds it): `Findings(Vec<Finding>)` (possibly empty: the rule ran clean),
  `NotAvailable { rule, engine, why }` (program not on PATH, or a graph measure with no Ting), and
  `Failed { rule, engine, code, stderr }` (the engine ran but its exit or output was not an answer: a crash,
  unparseable JSON). Neither of the last two is ever clean (mission 5).
- `run_rules(file: &RuleFile, repo: &Path, only: &[RelPath]) -> Vec<(rule id, RuleOutcome)>`, in rule-file order.
  `only` empty means the whole tree. An `only` entry names a file or a folder: a finding is kept when its path
  equals the entry or lies under it (WO-engines-7). Since milestone tao 10, `only` also cuts the work: each engine
  that can be given paths is given them (WO-engines-narrow). An engine that cannot is run over the tree, as before,
  and its findings are cut to `only`.
- Every finding: `path` relative to the rule file's folder; findings outside `Rule::applies` dropped; `rule`, `kind`,
  `severity`, `fix` from the rule; `owner` from `RuleFile::owner_for`; `what` the engine's message; `line` 1-based.
- `availability_in(engine: Engine, folder: &Path) -> Availability` (engines-eslint-local-bin, develop ec9844e; the
  one form since develop 36ae1a9 removed the PATH-only `availability`): `Available` or
  `NotAvailable { why }`, the same check `run_rules` uses and the same `why` as `RuleOutcome::NotAvailable`, for a
  rule file in `folder` (its canonical folder), with the same program the run uses: ESLint's
  `<folder>/node_modules/.bin/eslint` when that is a file, else PATH's; every other name, `node` included, on PATH.
  clippy needs both `cargo-clippy` and `clippy-driver`; the first missing name is the why. It also runs the engine's
  version probe and holds the version to the flag-and-feature rows that every rule of the engine uses
  (SPEC-engines-common, Not available only for a missing flag or feature); a version older or newer than the tested
  lines, or one it cannot read, is Available (ADR 0041); nothing else is run. It judges the engine, not a rule: the
  report's engines line asks it, for the rule file's folder (`availability_at`, develop 0f82d5f); a folder that
  cannot be canonicalized is `NotAvailable` naming it, never a PATH-only answer.
- `rule_availability_in(rule: &Rule, folder: &Path) -> Availability` (ADR 0045): whether the installed engine can
  run one rule here, with the `why` `run_rules` gives when it cannot. It is `availability_in` for the rule's engine,
  then every flag-and-feature row the rule uses: the rows for all the engine's rules, the rows for its params and
  config, and for an engine with a code list the row for its check's code (SPEC-engines-common, An engine that
  never says it does not know a check). The first row the installed version is below gives the `why`. `cctao rules`
  asks it for each rule, so it and `cctao check` give one answer per rule; `cctao baseline test` runs each rule's
  cases, so its run gives the same verdict and it does not ask again. It judges the
  engine and nothing about the run: a param the engine refuses, the rule's files and the run's base are settled by
  the run, in its order (SPEC-baseline, `only_with_base`: without `--base` such a rule is not applicable, which
  `cctao rules`, taking no base, does not judge; SPEC-cli, WO-cli-rules-not-applicable).
- `version_in(engine: Engine, folder: &Path) -> Option<String>` (engines-newer-warns): the version the probe reads
  for `engine` in `folder`, as `availability_in` takes it, not judged against the tested lines; `None` when the engine
  is not available, has no probe, or the probe read nothing. It shares the probe's memo with `availability_in`, so
  the engine is not probed twice in one command. The memo is the run's, not the process's: the program makes one
  per command and passes it with the ports, so each set of ports answers from its own `Processes`, and a test's
  fakes get a memo of their own (house rules 3 and 4).
- **A command that writes into the folder between runs makes a memo per run** (ADR 0135). `cctao baseline test` runs
  a case's rule on its base, writes the case's files, and runs it again in the same folder, so each of those runs
  gets a memo of its own. That costs one version probe per engine per run. A command that writes nothing into the
  folder keeps one memo for the command.
- **The folder's listing is read once per memo** (ADRs 0127 and 0135). git's listing of the rule file's folder
  (tracked, and untracked but not ignored, dot-named paths kept) is taken at most once per command, or once per run
  where the command writes into the folder between runs:
  - it is shared through the run's `ProbeMemo`, which holds it with the probe's answers; the program makes that memo
    and passes it with the ports;
  - the memo is held at the one function that lists the folder, so every caller reads it: the no-file check, and
    every engine handed cctao's file list or git's files (ast-grep among them);
  - each caller filters the listing as its own line says (ast-grep leaves out dot-named paths);
  - cli passes the same memo to its no-file check and to the run, so the no-file outcome and the run judge one
    listing;
  - a listing git cannot give is a failure, remembered as one, so every rule that needs it fails alike
    (SPEC-baseline, When git cannot list the folder).
- **The repository top and the ast-grep walk are asked once per folder per memo** (ADR 0149). The run's `ProbeMemo`
  also holds, by folder, the repository top (`tops`): the top `Repo::top` gives, resolved through
  `Files::resolve_dir`, or the failure of either step. It also holds the files ast-grep is handed there (`walked`).
  Each is asked at most once per folder per memo, and every rule of the run reads the same answer. An answer that
  fails is remembered as the same failure, so every rule that needs it fails alike. Each ast-grep rule's YAML is read
  for its languages once per rule, not once per file.
  - **A folder an engine is launched with is checked at its launch** (ADR 0149). Where an adapter gives an engine
    the repository top as a folder (sqlfluff's `HOME`, and `USERPROFILE` on Windows; mypy's config-search top), it
    takes the memo's top and resolves it again through `Files::resolve_dir` when it launches the engine, asked fresh
    each time. If the held top no longer resolves, or the memo holds a failure for the top, the engine is given the
    rule's folder instead; a held failure is not asked again. The held top was resolved at listing, and the folder
    may be gone by the time the engine starts, so the launch checks it. Two rules launched apart can then be given
    different folders only when the disk changed between their launches, and each is given the folder as it stood
    when it started. A top that failed at listing stays failed for the run, as every failure the memo holds does,
    even if it would resolve at a later launch; the rule's folder is the safe answer there.
- **A memo never outlives a change to what it answered.** A memo that holds an answer for a folder is not used after
  a `Repo::init` at that folder. Today the only `Repo::init` is cli's `make_folder`, which runs before the run's
  memo is made. A command that writes into the folder between runs already makes a memo per run (above).
- `newer_warning(engine: Engine, version: &str) -> Option<String>` (engines-newer-warns): the warning text of
  SPEC-engines-common, Newer than tested warns and runs, when `version` is newer than every tested line, else `None`.
  engines gives the text; cli prints it on stderr and sets the report's `tested` (SPEC-report, The engines entry).
- `entry_of(engine: Engine) -> &'static Entry` (crate root; engines-entry-total, develop ec9844e): the entry of
  `engine`, total, one arm per `Engine` variant. `entry_for` is gone (the contract stage).
- `HOME_VAR: &str` (crate root; engines-ci-fixes, develop f99e9ec): the variable that names the user's home folder,
  `USERPROFILE` on Windows and `HOME` elsewhere (SPEC-platforms, The home folder). cargo-audit's advisory database
  is found through it when `CARGO_HOME` is unset or empty.
- `env_name_eq(key: &OsStr, name: &str, windows: bool) -> bool` and `env_name_starts_with(key: &OsStr, prefix: &str,
  windows: bool) -> bool` (crate root; engines-env-name): whether a variable's name is `name`, or starts with
  `prefix`. Case is ignored for ASCII letters on Windows and kept elsewhere. They are the one home of that rule
  (house design rule 1): engines' own lookups use them, and so does cli's `env_vars_of` when it picks the variables
  `READ_NAMES` and `READ_PREFIXES` name.
- `EnvVars(pub Vec<(OsString, OsString)>)`, `READ_NAMES` and `READ_PREFIXES` (crate root): the environment engines
  is given, as (name, value) pairs, and the names and name prefixes cli fills it from (SPEC-layers, The environment
  is data).
- `ProbeMemo` (crate root): the run's memo of version probe answers, the folder's listing, and by folder the
  repository top and the ast-grep walk. The program makes it and passes it with the ports in `EnginePorts.memo`
  (the memo, listing, top and walk bullets above).
- An adapter may run its engine once for several rules of that engine (an optimisation, not a contract).

## Engine worker controls (1.3.x, ADR 0153)

For the allowance `N` from cli (SPEC-cli, Engine worker allowance), engines chooses the control and reports
what it applied to cli. Use the same decision for the command and its report. With no allowance, add no worker
argument or environment setting. Do not read or change the parent process environment in engines.

| Engine | Numeric control for the check, when supported |
|---|---|
| `ast-grep` | `--threads N` (approximate) |
| `ripgrep` | `--threads N`, including searches for other rules |
| `clippy` | `CARGO_BUILD_JOBS=N` for `cargo clippy`, not an argument to the lint driver |
| `golangci-lint` | `--concurrency N` |
| `pylint` | `--jobs N` |
| `mypy` | `--num-workers N`; respect `MYPY_NUM_WORKERS` |
| `pmd` | `--threads N` |
| `eslint` | `--concurrency N` |
| `sqlfluff` | `--processes N` |
| `rubocop` | `PARALLEL_PROCESSOR_COUNT=N` in the child environment |

- Apply the control to each check launch, including grouped rules, every path batch, the working tree and the
  base, and baseline cases. Count the added arguments in the command-line limit. Keep them on the engine side
  of any argument separator. Do not add check flags to version, help or availability probes.
- Preserve explicit caller controls. Do not override an existing setting with a stronger-precedence flag or
  append a competing option. Supply engine variables through the same name matching and environment data as
  other engine settings. Where applicable, set `RAYON_NUM_THREADS` and `GOMAXPROCS` in the child to `N` only
  if unset. A runtime pool setting alone does not establish a limit on an engine's workers. Do not edit configs.
- Report the effective numeric worker limit, not an observed thread count. A caller's known smaller limit is
  the one to report. Report **unbounded** relative to the allowance for a higher caller limit, an automatic or
  unknown count, an approximate control or a missing control. If the installed version or platform lacks the
  optional control, omit it and report unbounded; it is not a required rule feature. A failed invocation still
  fails normally. Never retry a failed check without the control to obtain a clean result.
- `detekt` has a parallel switch, not a count. `phpstan` has a config-only limit. Tao supplies no numeric
  worker control for either, or for `swiftlint`, `ruff`, `cargo-audit`, `clang-tidy`, `dart`, `shellcheck`,
  `hadolint`, `actionlint`, `yamllint`, `vulture`, `vale`, `stylelint`, `markdownlint`, `gitleaks`, `periphery`,
  `git`, `cargo-metadata`, `swift-package` or `ting`. Report these as unbounded when run. One SwiftLint process
  is not evidence of one worker. Do not count an unavailable engine as a launch.

Use isolated fixtures to check the arguments and child environment for each control, the count the fixture
actually uses and the bound reported to cli. Include caller settings below and above the allowance, a missing
control, an approximate control, and unchanged commands with no allowance. Exercise the batch and base paths
without using a real team's repository or measuring elapsed time.

## WO-engines-2..6: one adapter each (each = a pure argument builder + a pure parser + `which` for availability)
| Engine | Program and arguments | `check` means | Finding from |
|---|---|---|---|
| clippy | `clippy-driver -W help` in the Cargo root (the toolchain's lints and lint groups), then `cargo clippy --all-targets --keep-going --message-format=json --quiet -- --force-warn=<check> [--allow=<allow>...]` (`--warn=warnings` for `warnings`) in the Cargo root holding the rule file folder. `--keep-going` builds every member that can build after one fails, so each broken member reports its errors (ADR 0128) | a lint the running toolchain lists in `clippy-driver -W help` (`-` and `_` alike), e.g. `clippy::bool_comparison`, or `warnings` for every lint warning. A lint group is Failed before `cargo clippy` runs; so is a name the help does not list (unknown, renamed, a bare deprecated alias) and a `rustdoc::` lint, which clippy never runs. Help that cannot be read, or lists no group or no lint, is Failed. `clippy-driver` absent is NotAvailable | `compiler-message` records whose `code.code` equals `check` with `-` read as `_`, or for `warnings` every `level == warning` record with a `code`; primary span. An `E0602` or `renamed_and_removed_lints` message naming `check` as written or with `-` read as `_` is Failed |
| swiftlint | `swiftlint lint --reporter json --quiet --only-rule=<check> [--config=<config>]` | rule identifier; `custom_rules` is Failed before running: `--only-rule=custom_rules` runs no custom rule, so the rule must name the custom rule's own identifier | each JSON object; `rule_id == check`. stderr "is not a valid rule identifier" is Failed, never clean. A file printed without the folder's leading `/private` (macOS) is placed in that form; a checked violation under the folder in neither form is Failed |
| ruff | `ruff check --no-cache --output-format json --select=<check> [--config=<config>] .` | ruff selector: a rule code or code prefix (`E711`, `E7`, `F`), `ALL`, or a comma list of these; any other part (a rule name or category) is Failed before running | each JSON object whose `code` some part selects: `ALL`, or a non-empty part that is a prefix of `code`; `code: null` matches nothing. A stderr "has been remapped to" for a code `check` selects is Failed |
| ast-grep | `ast-grep scan --custom-languages ignore --rule <file> --json=stream` | rule YAML file, relative to the rule file folder; may hold several `---` documents (one per language) | each JSON line |
| ting | none yet | slop measure name | none yet: NotAvailable |
- Non-zero exit with parseable output is an answer (linters exit 1 on findings). Exit with no parseable output is
  `Failed`.
- **A failed clippy build keeps the compiler's errors** (ADRs 0124 and 0126). When cargo's `build-finished` record
  says `success: false`, the rule is Failed. Its `stderr` is cargo's stderr as printed. Its `errors` hold one line
  for each `compiler-message` record on stdout whose `level` starts with `error`:
  - each line is `<member>: <file>:<line>:<col>: error[<code>]: <message>`;
  - `<member>` is the package name in the record's `package_id`;
  - `<file>`, `<line>` and `<col>` are the primary span's `file_name`, `line_start` and `column_start`;
  - `<message>` is the first line of the record's `message`;
  - a record with no primary span gives `<member>: error[<code>]: <message>`, and one with no code drops `[<code>]`;
  - a line already written (the same error from a library and from its test target) is not written again;
  - **every failed member's first error line is always written,** whatever the count, members in the order their
    first error was printed. With `--keep-going` (the clippy row), cargo reaches every member that is not blocked by
    a broken one it depends on, so a failed member means each member that failed to build. A member that depends on
    a broken one is not built and prints no error of its own;
  - after them, the members' other lines are written in the same member order (each member's second line, then
    each member's third, and so on, each member's lines in the order printed) while fewer than 18 lines are
    written;
  - if lines are left over, a single `+N more` line takes their place, N being the count left out.

  The report keeps every `errors` line, after the tail of `stderr` (SPEC-report), so no failed member's first line is
  cut. A failed build with no error-level record, and every other Failed, has empty `errors`.
- `config` is passed where the engine takes one; never copied. **Every engine declares whether it takes a rule
  config** (ADR 0136): its entry states it in a field each entry must fill, with no default, so an engine cannot be
  added without saying. A rule that sets `config` for an engine whose entry declares none (today PMD, dart, vulture,
  Periphery, cargo-audit, clippy, ast-grep, git, markdownlint-cli2, cargo-metadata, swift-package, ripgrep and ting)
  is refused: Failed before anything runs, with the why `<engine> takes no config file; remove config from rule <id>`.
  It is never silently ignored, as a param the engine does not take is never ignored (SPEC-baseline, Which outcome
  wins).
- **ast-grep loads no native code from the repository** (ADR 0093). ast-grep reads an sgconfig by itself, even with
  `--rule`: the first `sgconfig.yml` or `sgconfig.yaml` in its working folder or a folder above it. For cctao, that
  working folder is the rule file's folder. Its `customLanguages` can name a native parser library, and loading it
  runs the repository's code.
  - Every ast-grep run passes `--custom-languages ignore`, so neither a user's setting nor a project ast-grep
    remembers as trusted can make it load one. That includes the version probe, `ast-grep --custom-languages ignore
    --version`: ast-grep 0.51.3 reads the sgconfig for `--version` too (ADR 0100).
  - Where that sgconfig declares `customLanguages`, every ast-grep rule of the rule file is refused: Failed before
    anything runs, with the why `<sgconfig> declares customLanguages, which can load native code; cctao does not
    run ast-grep there`.
  - Running anyway is not chosen. ast-grep would skip those languages without an error, so a rule in one of them
    would read clean when it checked nothing.
  - An sgconfig cctao cannot read, or that does not parse as YAML, is refused the same way, because cctao cannot
    tell whether it declares any. The why is `cannot read <sgconfig>: <error>; cctao does not run ast-grep there`.
  - cctao reads the sgconfig through `Files::read_single_link`: it follows no link, and takes only a regular file
    with a single hard link. A link, a hard-linked file, a folder or anything else at that name is one cctao cannot
    read, with that read's error as `<error>` (ADR 0104).
- **A gitleaks exception outside the rule file fails the rule** (ADR 0094, ADR 0095, ADR 0097, ADR 0100, ADR 0101). The rule file is the only home for an
  exception, so a gitleaks rule is Failed before gitleaks runs, and none of its findings is read, in these cases:
  - **The config declares an allowlist.** The config is the rule's `config`, else `.gitleaks.toml` in the rule's
    folder. The check covers that config and every file it `extend`s, at any depth: each `[extend] path` is joined to
    the rule's folder, and each file is read once. A key segment `allowlist` or `allowlists`, in any case and at any
    depth, declares one, whatever its value. The why names the file and the key path. A key that is not one of
    gitleaks' table names prints as `<key>`, so no config text that could hold a secret is shown.
  - **A config in that chain does not parse as TOML,** because cctao cannot tell whether it declares one.
  - **A config in that chain is there but cannot be read as text**, for the same reason. Text means UTF-8: a config
    whose read fails, or whose bytes are not UTF-8, is refused, since TOML is UTF-8 and a lossy read can change a
    key. The why names the file and the error: ``gitleaks config `<file>` cannot be read (<error>), so cctao cannot
    tell whether it declares an allowlist and reads no findings under it``, `<error>` being the read error or that
    the file is not UTF-8. A config that is not there declares nothing, and what gitleaks does with it is gitleaks'
    answer.
  - **`.gitleaksignore` in the rule's folder lists a finding,** meaning a line that is neither empty nor a `#` comment.
  - **`.gitleaksignore` in the rule's folder is there but cannot be read as a file,** because cctao cannot tell
    whether it lists a finding. That covers three cases:
    - a file, or a link to one, whose read fails;
    - anything else there that is not a folder, such as a pipe, a socket or a device, or a link to one;
    - a look at the name that fails for any reason other than nothing being there. Nothing is there when the look
      answers not found, or not a folder (a part of the path is a file, so nothing can be under it; ADR 0101).

    The why names the file and the error: `` `.gitleaksignore` in the rule's folder cannot be read (<error>), so
    cctao cannot tell whether it lists findings to ignore and reads no findings under it``. `<error>` is the read or
    look error, or `not a regular file`. One that is not there, or that gitleaks skips (a folder, a link to one, a
    dangling link: the gitleaks row of the "Narrowed by" table below), lists nothing.
  - A `.gitleaksignore` inside a narrowed path is not checked. A path that holds one makes the rule run over the
    folder (the same row), and gitleaks reads `.gitleaksignore` only at the top of what it scans, so that file
    excuses nothing.
- **params into ruff (SPEC-engine-settings, ADR 0034):** `ignore = ["<selector>", ...]` and
  `per_file_ignores = { "<glob>" = ["<selector>", ...] }`, Tao's silencers, merged with the project's ruff settings
  as SPEC-engine-settings says. Any other ruff param is Failed.
- **params.allow into clippy (WO-engines-8):** `params = { allow = ["<lint>", ...] }`, each passed as
  `--allow=<lint>`. A `warnings` rule is passed `--warn=warnings` with the allows after it, so they win and the rule
  leaves those lints out. A rule of one lint is passed `--force-warn=<check>` (ADR 0107), which no allow undoes, so an
  `allow` that names the rule's own check, as written or with `-` read as `_`, is Failed before clippy runs. The why
  names the param: the rule file's way to except a finding is an exception, which every report counts (ADR 0114).
- **One clippy pass (SPEC-scripted-checks, WO-engines-clippy-one-pass):** the clippy rules of a rule file share one
  `cargo clippy`, one `--warn=<check>` per rule, each rule reading back only its own code. A rule with `max_nesting`
  shares it, the pass run with its `CLIPPY_CONF_DIR`, when every sharer that sets it sets the same value, no
  `clippy::excessive_nesting` sharer leaves it unset, and the repository has no clippy.toml of its own for the
  workspace's packages; otherwise it runs alone. A `warnings` rule, and a rule whose
  `allow` list differs, run apart (SPEC-engines-common, WO-engines-shared-runs).
- **ast-grep check path:** a `check` path outside the rule file's folder (absolute, `..`, a symlink out)
  is Failed before reading. On every platform the YAML is opened part by part, without following any link, from the
  rule file's folder made canonical down to the YAML (ADR 0108). That folder is the one the rule file itself is read
  through (`Files::resolve_dir`), so links above it, such as macOS's `/var` and `/tmp` or a link in the repository
  on the way to it, are followed once, there. What was opened is checked: a path that meets a link, or a part
  replaced by something that is not a folder, while it is opened is Failed; a folder on that walk that cannot be
  opened (a traverse-only folder) is Failed naming that folder; a rule YAML that is not a
  regular file (a FIFO, a folder) is Failed without blocking; a file unlinked while it was opened, or with more than
  one hard link (any second name, inside the folder too), is Failed (rule 12). On Windows a link here is a symbolic
  link or a junction, what std's `is_symlink` reports; a file or folder that is another kind of reparse point, such as
  a OneDrive file, is read as the file it is (SPEC-platforms, Other differences on Windows; ADR 0021).
  - **Three of these refusals have a setting** (ADR 0141, ADR 0146). Each is set in the rule file's
    `[refusal_overrides]` (SPEC-rules), and its default is unset, so the refusal above holds. Each lifts only its own
    refusal. Every other way the read fails (not a regular file, changed while opened, a folder that cannot be
    opened, a file that cannot be read) has no setting.
    - **`ast_grep_rule_outside_folder`.** Refused: `ast-grep rule <check> is outside the rule file's folder (override:
      ast_grep_rule_outside_folder)`. When set, a `check` path that is absolute or climbs with `..` is read where it
      points: a relative one is joined to the rule file's folder, with `..` resolved as text. The walk starts at the
      YAML's own folder made canonical (`Files::resolve_dir`), so links above that folder are followed once, there, as
      they are above the rule file's folder for a path inside. That covers a link in the part the path climbs
      through.
      - The absolute-path why, `ast-grep rule <check> is an absolute path: a check names a file inside the rule
        file's folder`, is this refusal too. It also ends `(override: ast_grep_rule_outside_folder)` (engines #18379).
      - A path that climbs out and, resolved as text, comes back inside the rule file's folder is read as a path
        inside: walked from the rule file's folder, following no link unless `ast_grep_rule_through_links` is set.
      - On Windows a drive path (`C:\rules\x.yml`) is read like any absolute path. One Windows-only row proves it.
    - **`ast_grep_rule_through_links`.** Refused: `ast-grep rule <check> meets a link: cctao opens a rule YAML without
      following links (override: ast_grep_rule_through_links)`. When set, the YAML is opened following every link on
      its path and at the YAML itself. What it reaches must still be a regular file, and must still lie inside the
      rule file's folder made canonical, unless `ast_grep_rule_outside_folder` is set too. A link that leads outside
      is refused with the outside why.
    - **`ast_grep_rule_hard_linked`.** Refused: `ast-grep rule <check> has more than one hard link: cctao reads a rule
      YAML only when its folder holds the only link (override: ast_grep_rule_hard_linked)`. When set, a YAML with
      more than one hard link is read. It must still be a regular file, opened as the two settings above say. It is
      read through `Files::read_still_linked` (SPEC-layers), so a YAML unlinked while it is opened is still Failed,
      `ast-grep rule <check> changed while it was opened`.
    - The settings cover every rule YAML cctao reads for an ast-grep rule of that rule file, the `resolve` config
      included (engines #18379). It goes through the same read, so its why, `cannot read resolve config <config>:
      <why>`, carries the same ending.
    - Each setting set in the rule file is listed in the report's `overrides_in_force`, with the rule file as its
      file (SPEC-report).
    - Tests: each refusal is tested with its setting unset (Failed, the why naming the setting) and set (the YAML is
      read). Also: a link that leads outside, with only the link setting set, is Failed with the outside why.
- **params into ast-grep (Done 3):** the rule YAML may contain `{{name}}`; the adapter writes a copy to a temp file
  with each `{{name}}` replaced: a list param by its items regex-escaped and joined by `|`, a string as written. An
  unknown `{{name}}` is `Failed`. The temp file is removed after the run.
- **ting:** every ting rule is `NotAvailable`, with or without `ccting` on PATH, with the why `no adapter for ting in
  this build`. Code Chi Ting (`ccting`, which replaced Tessera) defines no finding record for cctao to read yet. Its
  adapter is a later WO, opened when Ting defines one.
- clippy keeps the repository's own `target/`. It runs in the Cargo root holding the rule file folder but reads
  span paths against the workspace root (`cargo locate-project --workspace`), so a rule file inside a workspace
  member works.
- **The files an engine checks are the files it checks by itself.**
  Where cctao lists the files an engine's run checked, the list is the engine's own default set at the version
  ENGINES.md names, never a narrower one. ruff's is `*.py`, `*.pyi`, `*.ipynb` and `pyproject.toml` (ruff's
  default `include`), so a ruff rule covers notebooks and a notebook-only folder is not no-file. The no-file check
  is never narrower than that set either: for ruff, pylint and vulture it matches by path only (a rule whose paths
  cover any file runs), which is broader. The lead confirms the set with `ruff check --show-files` on a throwaway folder before coding it.

- Every engine after these five came in its own WO with a new `Engine` variant in rules, in the waves of
  SPEC-engines-common (Pylint, Clang-Tidy and golangci-lint among them); OCLint was dropped there. No formatter is
  an engine.

## WO-engines-narrow: a narrow check runs a narrow engine (milestone tao 10, ADR 0014)
Bob's outside review (2026-12-02): "Narrowing paths must cut the work: pass the paths to each engine that accepts them, so a
narrow check runs a narrow engine; say per engine which cannot."
- **The promise:** with `only` given, each engine that can be given paths is run on those paths alone. Its findings
  are the ones the whole run would give, cut to `only`. An engine that cannot give that same answer when narrowed is
  run as before, over the folder, its findings cut. ENGINES.md names it with its reason.
- **The engine's own exclusions hold:** a narrowed run never checks a file the whole run would leave out. Where an
  engine checks a file it is given by name even when its own settings exclude it, the adapter passes the engine's
  flag that keeps them (ruff's `--force-exclude`, RuboCop's `--force-exclusion`). An engine with no
  such flag is given only folders, or is not narrowed.
- **What the adapter judges, it judges over the paths.** A narrowed rule's own checks of its files are made over the
  files under `only` alone: markdownlint's reading of the configs that apply, stylelint's printed config for each
  file, and RuboCop's search for a file its stock config inspects and the repository's config left out. A file
  outside the paths neither stops nor fails the rule, since the narrowed run never reads it.
- **No file under the paths:** a rule none of whose files lies under `only` is not run, whatever its engine. Its
  outcome is not applicable, with the why "no file of the rule under the paths given". That holds for a repository's
  own rule too, so it is never "covers nothing" and never exit 6: the rule file is not at fault. It is not clean
  either, since nothing was checked (SPEC-baseline, Which rules apply). The rule's files are listed as the no-file
  check lists them: tracked, and untracked but not ignored. The report lists such a rule as not applicable, with
  this why, whether it is the repository's own or a baseline rule; never as covering nothing.
- **A tracked file under the paths that is not in the working tree** (ADR 0150; creator's sparse observation,
  Orc-Tao #18879). On a narrowed run, a file git tracks under `only` whose index entry is not checked out is still
  never handed to an engine, but it is never left unmentioned either: it goes in the report's `skipped` list
  (SPEC-report), so a named file that was not checked never reads as clean. The two states are ccvcslib's:
  - left out (`WorkTreeState::LeftOut`: git's skip-worktree, a sparse checkout's cone), whether or not the file is
    on disk: the why is `git marks it skip-worktree; no engine was given it`;
  - missing (`WorkTreeState::Missing`: deleted, or outside a jj sparse folder, which sets no skip-worktree bit): the
    why is `tracked but not in the working tree; no engine was given it`.

  Each narrowed rule whose files would include the path gives one entry, with that rule and its engine. Whether they
  would is judged from the path alone, by the same tests the rule's listing makes (its scope, its extensions or
  names, ast-grep's dot-part exclusion). A rule whose listing needs the file's contents (ShellCheck's extensionless
  scripts, judged by their first line) cannot judge a file that is not there, and gives no entry for it, as a file it
  cannot read is left out (SPEC-engines-common). The entries come from the listing the run already has (the memo
  keeps every tracked entry with its state), so they cost no git call. A rule with other files under the paths runs
  on those, and its outcome is what they make it. A rule whose only files under the paths are such files is not run:
  its outcome stays not applicable, with the why "no file of the rule under the paths given" (above), exit 0, never
  Failed: the rule whose every file is skipped is Failed only when its engine ran (SPEC-engines-common), and this one
  never ran. The entries say which files went unchecked. The entries never
  change the exit code. A whole run, the rule file's folder named as the path included (SPEC-cli), is unchanged:
  its listing keeps only checked-out files and adds no entry, since nobody named a path. Under `--base` the entries
  come from the head's run only, as every skipped file does (SPEC-cli).
- **A narrowed rule's files, per engine:** where the no-file check has no list of its own for an engine, a narrowed
  run takes the engine's default set (as above: the engine's own, never narrower) for both the no-file check and the
  paths it hands the engine. ShellCheck: its scripts list. SwiftLint and Periphery: `.swift`. golangci-lint: `.go`,
  so a narrowed path with no Go file yields no package (`.` included). RuboCop: Ruby's default set (`.rb`, `.rake`,
  `.gemspec`, `.ru`, `Gemfile`, `Rakefile`). ESLint: `.js`, `.mjs`, `.cjs`, `.jsx`, `.ts`, `.mts`, `.cts`, `.tsx`.
  ast-grep: the extensions ast-grep gives the rule's language. cargo-audit: `Cargo.lock` by name. git, gitleaks and
  ting: every file. A whole run is unchanged. Limit, named in ENGINES.md: a config that adds files beyond the
  default set (an ESLint `files` pattern, a RuboCop `Include`, an ast-grep `languageGlobs`) is not followed on a
  narrowed run, so such a file alone under the paths reads not applicable, never clean. Nor is `languageGlobs`
  followed in an ast-grep whole run's no-file check (below), so a folder whose only files of the rule's language
  come through it reads `no file its engine checks`, never clean.
- **The files cctao hands ast-grep** (ADR 0120): the files git lists under the rule's folder (tracked, and untracked
  but not ignored), leaving out any path with a part whose name starts with a dot. A whole run hands all of them, and
  ast-grep keeps those of the rule's language. A narrowed run hands only the files of the rule's language under the
  paths. A whole run with no listed file of the rule's language runs nothing, with the why `no file its engine
  checks`; a narrowed run with none under the paths is not applicable, with the why "no file of the rule under the
  paths given" (above), never covering nothing. Outside a git repository the rule fails, as a failed listing does.
  The contents of submodules and nested repositories are not handed over.
  - **A file of the rule's language** (ADR 0136) is one whose extension some document of the rule YAML takes, by
    that document's `language`. A document of only blank lines and comments is skipped. A document with no
    `language`, with a language ast-grep does not list (a `customLanguages` name, which every run ignores, above),
    or that does not parse takes every file, and so does a rule YAML with no document at all. cctao cannot tell
    which files such a document would take, so every listed file is the rule's; ast-grep checks what it parses and
    reports only what it matches, and nothing is silenced.
- **How each engine narrows, from its own command line.** The engines lead confirms each row on a throwaway folder
  before coding it, as with the default file sets. A row whose narrowed run does not give the same answer moves to
  "cannot", and the hand-back names it.

| Engine | Narrowed by |
|---|---|
| ruff | the folders holding the paths (`.` at the top; a folder under another dropped), in place of `.`, with `--force-exclude`: ruff applies its config's `include` only to files it finds in a folder, never to a file it is named |
| ast-grep | the paths as arguments to `scan` |
| pylint | the paths as arguments, in place of `.`, except a rule whose check compares modules (`duplicate-code`, `cyclic-import`): that rule cannot, and runs apart (below) |
| ESLint | the paths as arguments, in place of `.`; `--no-ignore` is kept, and it turns ESLint's ignores off for a named file as for a folder, as in the whole run |
| RuboCop | the paths as arguments, in place of `.`, with `--force-exclusion` |
| PMD | the paths as its input |
| detekt | the paths as its input |
| Dart | the paths as arguments, in place of `.` |
| golangci-lint | the Go packages that hold the paths (`./<folder>` each, `./<folder>/...` for a folder), in place of `./...`: Go is checked a package at a time. A pattern that matches no Go file is left out; when none is left, the rule is not applicable |
| clippy | the packages holding the paths among those a run with no `-p` lints: the workspace default members `cargo metadata --no-deps` lists (in a member's folder, that member alone), `-p <package>` each. A path only in another member is left out, as the whole run leaves it out; when no path lies in such a package, the rule is not applicable. A cargo that lists no `workspace_default_members` fails the rule. A check finer than a package cannot be narrowed, and cargo still builds what they depend on |
| gitleaks | each path given to `gitleaks dir`, one run per path. A run with no config of its own is given `--config=.gitleaks.toml` when the folder has one; a path holding its own `.gitleaks.toml` or `.gitleaksignore` cannot, and the rule runs over the folder. The folder has a `.gitleaks.toml`, and a path holds its own settings, when gitleaks, run there, would read them. gitleaks follows a link at either name. So a `.gitleaks.toml` counts when it is a file or a folder, or a link to either (gitleaks takes a folder as its config and fails), and not when it is a dangling link. A `.gitleaksignore` counts when anything is there but a folder, a link to one, or a dangling link (gitleaks skips those): a file, a link to one, or a pipe, socket or device. In a path, either name also counts when cctao's look at it fails for any reason other than nothing being there, such as permission denied or an I/O error, since cctao cannot tell; the rule then runs over the folder, where gitleaks does not read it (ADR 0111). The folder's own `.gitleaks.toml` is read by the gitleaks guard above before any of this, and a read that fails there fails the rule. A look that answers not found, or not a folder (the path is a file, so nothing can be under it), means nothing is there (ADR 0101) |
| markdownlint-cli2, yamllint, actionlint, Hadolint, Vale, stylelint, SQLFluff | the file list cctao already hands them, cut to the paths |
| SwiftLint | **cannot:** given no Swift file it says `No lintable files found`, and it lints a named file its `included` leaves out |
| PHPStan | **cannot:** a function in a file it is not given goes unresolved |
| ShellCheck | **cannot:** it follows a sourced script only when that script is given too |
| Clang-Tidy | **cannot:** a header's findings come through the sources that include it |
| mypy | **cannot:** a module found only through its file stops resolving |
| vulture, Periphery | **cannot:** code nothing uses is a question about the whole program; a narrower input shows code used elsewhere as unused |
| cargo-audit | **cannot:** it reads one `Cargo.lock` |
| cargo-metadata, swift-package | **cannot:** the layers are a question about the whole package graph |
| git | **cannot:** `co_change` and `test_ratio` judge the whole change |
| ting | never available |

- **Paths on a command line go in batches** (ADR 0092). This covers every run that names files or folders as
  arguments:
  - each engine the table narrows by its paths;
  - each engine handed cctao's file list;
  - ripgrep.

  Such a run passes its paths in batches, so that each command line stays within Windows' limit of 32,767
  characters, counting the program and every other argument. The same limit holds on every OS.
  - A batch takes the paths in order until the next one would pass the limit. A path that passes it alone runs
    alone, and the system's refusal fails the rule.
  - The batches of a run make one counted run. Its key is SPEC-savings' run key ("A run counts once per session"),
    made from the files the run lists, not from its command lines, so it holds every file the batches checked. No
    other key is made. Their findings are merged in batch order.
  - The first batch that fails fails the run with its why, and no later batch runs.
  - Batching gives the same answer as one run, because each of these engines judges a named file on its own. A rule
    that judges across files cannot narrow (the rows above), so it is never batched.
  - A run of an engine that judges the whole program is never batched, even when one of its arguments lists many
    paths (ADR 0102). vulture is such an engine: its `--exclude=` names every git-ignored Python path, and splitting the run
    would split the program it judges. When such a command line would pass the limit, the rule is Failed before the
    engine runs, with a why naming the limit. That is the only bound on the argument's length.
  - The same holds for an engine handed cctao's file list that cannot narrow (ADR 0110): mypy, Clang-Tidy,
    ShellCheck, PHPStan and SwiftLint (ADR 0112). Their runs are never batched. When the command line would pass the limit, the rule is
    Failed before the engine runs, with vulture's why naming the limit, on every OS.

- **A rule that cannot narrow, of an engine that can,** runs apart, in a run of its own over the folder, as before,
  and its findings are cut to `only`. pylint's `duplicate-code` and `cyclic-import` rules are such rules. They never
  share the narrowed run of the engine's other rules, so the narrowed run gives those rules the same answer and the
  apart run gives these theirs. It is one more counted run, as for vulture.
- **With `--base`,** the base run is narrowed the same way (WO-engines-base-run).
- **Savings:** a narrowed run's key holds the files it checked, as any run's does (SPEC-savings), so a narrow run and a
  whole run are different keys.
- Tests (rule 11):
  - ZIT, for each installed engine that narrows: on files the test makes, the narrowed run's findings equal the whole
    run's cut to the same paths, with a file inside and a file outside the paths, and a file the engine's own settings
    exclude given by path;
  - ZIT, the same for clippy and golangci-lint by package;
  - ZUT: each adapter's command with and without `only`;
  - ZUT: a rule with no file under `only` is not applicable with the why above, an own rule included.
  - Validation: `cctao check <file>` in a throwaway repository with two Python files gives ruff only that file, and
    the savings line counts its run's characters, fewer than the whole run's.

## WO-engines-base-run: the same rules run on the base commit (milestone tao 10, ADR 0011)
`cctao check --base` compares the base's findings with the head's (SPEC-report WO-report-3). engines gives the base's
findings with one public function beside `run_rules_versioned_at`. It takes the rule file, the repository, the
`only` paths, the base commit and the ids of the rules to run, and gives their `CheckedRules`. engines names its exact
signature in its hand-back. The function runs nothing on the working tree and filters nothing: comparing is report's.
- **A copy of the base:** engines makes a new folder `cctao-base-<pid>-<n>` in the system's temporary folder, made
  only if nothing is there. ccvcslib's `make_working_copy_at`, asked at the repository top, makes a working copy of
  the base commit in its fixed child `base`; "the copy" below is that child, and the rule file's folder sits at the
  same relative place under it. It shares the repository's stored objects and changes nothing in the repository: no
  branch, no worktree entry, no index.
- **The head's environment, linked:** at the same relative place in the copy, a link to each entry the head's
  working copy ignores (ccvcslib's `ignored_folders`, asked at the top) and to each nested repository the working
  copy tracks (the paths of ccvcslib's `nested_repository_pins`, asked at the top; `nested_repositories` lists a
  checked-out submodule's files rather than the submodule). Entries are taken in that order. An entry is skipped,
  with no link made, when it is missing at head (on every OS), when the copy already holds something at its path, or
  when it lies under an entry already linked. So each engine
  finds the same installed tools, plugins and dependencies on the base as at head: ESLint's `node_modules/.bin`,
  PHPStan's `vendor`, Dart's `.dart_tool`, an ignored build folder, and cargo's `target`. cargo keeps each package's
  build apart by its path, so clippy's base build reuses the head's built dependencies and overwrites nothing.
  - **What sits beside the top, linked** (house rule 3, ADR 0061). A path dependency outside the repository, such as
    cargo's `path = "../ccsrvlib"`, names a place relative to the head's top. So the folder `cctao-base-<pid>-<n>`,
    the copy's parent, gets a link to each entry of the head top's parent folder, under the entry's own name, except
    the top itself. `../ccsrvlib` then reaches in the copy what it reaches at head. An entry is skipped, with no
    link made, when its name is `base` (the copy's own name) or when it is missing at head. They are removed as
    every link is (Removed every time, below). Left: a path two or more levels up (`../../x`), and a dependency on
    a sibling named `base`; each resolves in the copy to nothing, so the engine's own error is the rule's outcome.
  - ZIT: a throwaway folder holding a crate and, beside it, a path dependency `../dep`; `--base` runs clippy on the
    copy with no build error from the dependency.
  - **A compile database is copied, not linked** (ADR 0024). clang-tidy finds a `compile_commands.json` or
    `compile_flags.txt` in a source's folder or one above it. Its paths name the head's sources and headers, usually
    absolutely. Linked, it would compile the base's sources against the head's headers, and a changed header that
    breaks an unchanged source would read as old. So a file of either name that would be linked is written into the
    copy instead. Only an entry that is itself one of those two files is written in, a link at the top into `build/`
    included; one inside a linked folder stays linked. In it, each path that names a place under the head's top is
    made to name the same place under the copy's top, so the base run reads the base's sources and headers. A
    relative path taken from a folder the copy links is made absolute first, since `..` from a link leads back into
    the head. An entry of `compile_commands.json` holding both `arguments` and `command` has `arguments` rewritten
    and `command` removed. On a Windows host the MSVC and clang-cl path flags are rewritten too: `/I`,
    `/external:I` and `/FI`, attached or as the next argument, and `/Fo` and `/Fe`, attached; on other hosts they are
    not. engines names how it rewrites in its hand-back.
  - On unix a link is a symbolic link. On Windows a folder's link is a junction and a file's is a hard link; neither
    needs a special right.
  - An engine that would build into a linked folder over the head's own build is given a build folder of its own in
    the copy for the base run. Periphery is one: SwiftPM's `.build` is not kept apart by path. Its adapter names the
    flag in its hand-back.
  - **A file an engine rewrites in place is copied, not linked.** That is an ignored `Cargo.lock` alone: cargo is the
    one engine that rewrites an ignored file in place, and a link would let the base run change the head's. The
    others only read what is linked (`node_modules`, `vendor`), and Periphery builds in a folder of its own (above).
    `.dart_tool` joins the list only if a test shows `dart analyze` writing it.
- **The run:** the rules given, run as `run_rules_versioned_at` runs them, in the copy. The rule file's folder is at
  the same relative place in the copy. The base commit is passed as the run's base, so an `only_with_base` rule runs.
  `only` is the head's, plus the base path of each file renamed since the base whose new path lies under an `only`
  entry. A finding's path is relative to the rule file's folder, as always.
- **When it cannot run:** a copy that cannot be made, a link that cannot be made, or a compile database that cannot
  be read or rewritten makes every given rule `Failed` with no code and that why. An outcome that is not findings is returned as it is. cli reads it (SPEC-cli WO-cli-1).
- **Removed every time:** when the run ends, whatever it came to, each link is removed as a link, never followed,
  and then the folder engines made, from its creation; a folder engines did not make is never removed. A link must
  never lead the removal into the head's folders. A copy that cannot be removed is a line, `cctao: cannot remove the base copy <folder>: <e>`, written to the writer the caller passes (cli passes its stderr, through the escape of SPEC-cli; ADR 0116); the output and the exit code are unchanged.
- **Cost:** under `--base`, each rule with a finding at head runs a second time, except the change rules (the `git`
  entry and ast-grep's count mode), which never run on the base. clippy builds the base's changed packages, and
  Periphery builds the base. ENGINES.md gains this cost with the reference update that follows the base run's landing.
- Tests (rule 11): ZIT on throwaway repositories: the copy holds the base's tracked files; an ignored folder and a
  tracked nested repository are linked, and an entry the base tracks is not; ESLint found through a linked
  `node_modules/.bin`; after the run, the copy is gone and the head's linked folders are whole; a file renamed
  since the base is cut by `only` under its base path. On Windows, the same with junctions and hard links.
  - A checked-out submodule is linked as one entry, not as its files.
  - (ADR 0024) An ignored `compile_commands.json` naming the head's paths is copied, not linked; the case's file may
    be a link at the top into an ignored `build/`. clang-tidy's base run reads the base's version of a header changed
    since the base, and the head's database is unchanged after the run. Where clang-tidy is not installed, the case asserts NotAvailable.

## Tests (rule 11)
- ZUT: every argument builder; every parser on captured engine output (real output captured once into fixtures);
  param templating; outcome on an absent program (given `which` = None). No engine runs in a ZUT.
- ZIT: each installed engine on files the test makes in a throwaway repository it removes (clippy on a tiny crate,
  no dependencies); a test whose engine is not installed asserts NotAvailable, never skips silently.
