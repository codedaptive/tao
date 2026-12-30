# SPEC report (2026-11-17)

Governed by: MISSION-temperare-2026-11-16.md (What 3, 4; Must match 4, 5, 6, 7, 8, 9; Done 2, 5, 7) and
CHARTER-tao.md (what it does 7; always true 4, 7). Depends on rules and ports: it reaches git, files and the clock
only through `ports::Repo`, `ports::Files` and `ports::Clock` (wave4-report-ports, develop 0d928447; ADR 0080). host,
ports-fakes, procio and repo-git only in its tests.
Takes engines' outcomes as `Vec<(rule id, rules::RuleOutcome)>`, handed in by cli; the type lives in rules
(WO-rules-7), so report needs no dependency on engines.

## Interface: report's own Oid, its error, and the base filter (report-own-oid, develop 7cb9c0b)
- `report::Oid` is report's own type: a git object id of 40 or 64 lowercase hex digits. `Oid::parse(&str) ->
  Option<Oid>` is the only public way to make one; it has `as_str`, `Display`, and derives Debug, Clone, PartialEq,
  Eq, Hash, PartialOrd, Ord.
- `ReportError` is `Vcs(ports::RepoError)` (the working-copy top, the added lines, the untracked entries, the
  paths changed since the base, or the bytes of a base file the comparison reads, could not be asked) or
  `Folder { folder, why }` (the rule
  file's folder or the repository top cannot be resolved through `Files::resolve_dir`, or the folder lies outside the
  repository). There is no Git variant.
- **`ReportPorts`** (ADR 0080) is the ports report reaches, built once by the program and passed by reference:
  `ReportPorts<'a> { pub repo: &'a dyn ports::Repo, pub files: &'a dyn ports::Files, pub clock: &'a dyn
  ports::Clock }`, a plain struct with public fields and no methods. Each public entry below that reaches git, a file
  or the clock takes `ports: &ReportPorts` as its last argument, and no entry takes a port on its own. A test builds
  one from the fakes.
- **The comparison is public** (WO-report-3), so cli's baseline test judges a change case with the filter
  `cctao check --base` uses:
  - `keep_caused(head: Vec<Finding>, base: &[Finding], rules: &RuleFile, top: &Path, base_commit: &Oid, folder:
    &Path, ports: &ReportPorts) -> Result<Vec<Finding>, ReportError>`, the comparison (WO-report-3, the comparison):
    given the head's findings, the base's findings of the same rules, the rule file, the repository top as
    `Repo::top` gives it, the base commit and the rule file's folder relative to the top, it keeps the head's
    findings the change caused. The rule file tells it the change rules, whose findings it keeps as they come. It asks
    `ports.repo`, at the top, for `changes` from the base, `added_lines`, and the bytes of each base file a key
    needs at a changed path (below; `read_no_follow_at_revision`, SPEC-layers, What ports promises); it reads the
    head's files through `ports.files.read_no_follow` under the top. Both reads follow no link (WO-report-3, A
    finding's key).
    - **A base file a key needs** (ADR 0138) holds a base finding with a line, of a rule that is not a change rule,
      whose rule and path (the path as the head names it, A finding's key) are those of a head finding. No other
      base file is read. A finding with no line needs no text, since its key has none. A change rule's findings are
      kept as they come. A base finding whose rule and path no head finding has meets no head finding's key
      whatever its text, so it is given empty text.
    - **A changed path** is read at the base. It is of two kinds (ADR 0148):
      - a path `changes` names: it lists the path itself, a folder above it, or the path as a rename's old path
        (Renamed from). A folder swapped for a link is listed as the folder alone, and the files under it are read
        at the base. A renamed file's old path is read at the base, so its findings key by the old path's text;
      - a path whose working-tree read gives `FileError::Link` (a link on the way, a Windows junction included, or a
        file standing where a folder should be), whatever `changes` says.
    - **Any other path is unchanged**, and its base text is the head's: the working-tree bytes
      `ports.files.read_no_follow` gives, with no read at the base (ADR 0148).
    - A read that gives no bytes is empty text (A finding's key). A base read that fails is `ReportError::Vcs`, and
      the comparison gives no findings. A base file that is not read at the base cannot fail it.
  - The added-lines filter is report's own, not public (ADR 0062; WO-report-3, added lines). A path whose change
    kind is added counts as wholly added, and so does an untracked file. A finding's path is taken from the rule
    file's folder to the repository top. The mode keeps, in report order:
    - every finding of the `git` engine, at any line or none;
    - every finding under an untracked nested repository, at any line or none, with no added line needed;
    - any other finding with a line, when that line was added since the base;
    - any other finding with no line, when its file gained at least one line (a file that only lost lines brings
      none).
    It drops every other finding. `keep_caused` and `build_report_with_no_files_checked` ask git for the added lines
    through one function in report.
- **The change rules' ids are public** too, so cli's comparison leaves the same rules out of the base run that
  `keep_caused` keeps as they come (SPEC-cli WO-cli-1):
  - `change_rule_ids(rules: &RuleFile) -> Vec<&str>` gives the id of every ast-grep rule of the rule file in count
    mode (its param `count` is `rules::SETUP_VS_TESTS`), in rule-file order (`RuleFile::rules_in_order`).
  - A not-applicable rule is in the list too: being a change rule is a fact about the rule, not about a run. A
    not-applicable rule has no finding at head, so its place in the list changes no run.
  - The `git` rules are not in the list. A caller tells them by their engine, as `keep_caused` does.

## Interface: the approval check (milestone tao 10, WO-report-2; as built, develop d9e9014)
- `ApprovalCheck { by: Option<rules::ApprovalsBy>, checked: bool, unverified: Vec<(rules::Exception, String)> }`
  (Debug, Clone, Default, PartialEq, Eq) is what cli hands report.
  - `by` is the governing `[approvals]` table's `by` (`rules::governing_approvals`), None without one.
  - `checked` is true when cli checked approvals on this run.
  - Each `unverified` entry is an exception cli checked and did not verify, with the verdict's why. A verified
    exception has no entry.
  - An entry is matched to the rule file's exceptions by equality, and one that matches none is ignored.
  - `ApprovalCheck::default()` means nothing was checked.
- The entries cli calls take the check, then the ports (`ReportPorts`, above). Both return `Result<Report,
  ReportError>`:
  - `build_report_with_no_files_checked(rules, outcomes, base: Option<(&Path, &Oid)>, no_files, check:
    &ApprovalCheck, ports: &ReportPorts)` builds the report with no base, or in the added-lines mode;
  - `build_report_compared_checked(rules, outcomes, base: (&Path, &Oid), base_findings, no_files, check:
    &ApprovalCheck, ports: &ReportPorts)` builds it in the comparison mode.
  - Each reads the report's day from `ports.clock` (`wall_secs`, as a UTC day), and with a base finds the repository
    top through `ports.repo.top` and the rule file's folder under it through `ports.files.resolve_dir`.
- A caller with nothing checked passes `&ApprovalCheck::default()`, so `unverified` is empty and `approvals` is
  `{"by": null, "checked": false}`. There is no builder without `check` (ADR 0062).
- Two public types back `Report.unverified` and `Report.approvals`:
  - `Unverified { rule, path: rules::RelPath, what: Option<String>, expires, reason, approved, why }`. `expires` is
    `YYYY-MM-DD`, or `""` when the exception has none. It is serialized in that field order, with `what` null when
    None.
  - `ApprovalsReport { by: Option<rules::ApprovalsBy>, checked: bool }`, serialized as `{"by":
    "author"|"signature"|null, "checked": bool}`.

## WO-report-1: the report
- Input: the `RuleFile`, the outcomes, an optional base `Oid` with the repository path, the rules the engines found
  no file for (rule id and the engines' why), in the comparison mode the base's findings, and cli's `ApprovalCheck`.
  The entries that take them are under "Interface: the approval check" above.
- `Report` (serde, the `--json` body): `findings` (kept), `silenced` (each finding with the exception that matched
  it), `exceptions_in_force` (count, always present, mission 4: `RuleFile::exceptions_in_force` plus the
  `settings_silenced` entries, SPEC-engine-settings), `settings_silenced` (always present, `[]` with none),
  `not_available` (rule, engine, why), `failed` (rule, engine, code, stderr tail: the last 20 lines of the rule's
  `stderr`, then every line of its `errors`, uncut, so the tail can pass 20 lines; ADR 0126), `base` (the Oid or
  absent),
  `base_mode` (`"compare"`, `"added_lines"`, or null without a base; WO-report-3), `counts` (findings by severity
  and by kind; silenced; not available; failed).
- **`skipped`** (ADR 0042; built after the stop lifts): `[{"rule": "<id>", "engine": "<engine>", "path": "<path>",
  "why": "<text>"}]`, always present, `[]` with none. Each entry is a file of the rule that was not checked: one an
  engine could not read through while the rule's other files were checked (ShellCheck's unparsed scripts first;
  SPEC-engines-common), or, on a narrowed run, a tracked file under the paths that is not in the working tree, which
  no engine was given (SPEC-engines, A tracked file under the paths that is not in the working tree; ADR 0150).
  `counts` gains `skipped`, its
  length. Text: one line per entry after the failed lines, `skipped: <path> (<rule>): <why>`; the counts line is
  unchanged. A skipped file never sets an exit code: the rule's other files do.
  - **Interface** (as built, cli batch f8f8866b; ADR 0048): `report::Skipped { rule: String, engine: rules::Engine,
    path: rules::RelPath, why: String }` (Debug, Clone, PartialEq, Eq, Serialize) is one entry. cli adds the list
    to a built report with `Report::with_skipped(self, Vec<Skipped>) -> Report`, which sets `skipped` and
    `counts.skipped` and changes nothing else. cli hands it the head's skips only, in every mode: in the
    comparison the base run's skips are left out.
- **`uncertain`** (ADR 0137): `[{"rule": "<id>", "engine": "<engine>", "path": "<path>", "why": "<text>"}]`, always
  present, `[]` with none. Each entry is a place where a rule ran but cctao cannot tell whether the rule's check was
  applied there, so no finding there is not a verified clean result. `counts.uncertain` is its length. Text prints
  one line per entry after the `skipped:` lines, `uncertain: <path> (<rule>): <why>`, and the counts line ends
  `, Q uncertain`, `0` included. An entry never sets an exit code. Entries come from the head's runs only, as
  `skipped`'s do. A narrowed run (`cctao check <path>...`; SPEC-engines, No file under the paths given) keeps only
  the entries under its paths, as it keeps skipped files: a changed file's entry when the file is under one of
  them, and a SwiftLint config's entry when a covered file in that config's folder is. There are two kinds, each
  built from what cctao already reads:
  - **A SwiftLint subfolder config** (SPEC-engines-common, SwiftLint; ADR 0125). For a SwiftLint rule that ran, each
    `.swiftlint.yml` in a subfolder holding a covered file whose `disabled_rules` names a rule other than the check's
    identifier gives one entry. `path` is that config, relative to the rule file's folder. The why is `disables
    <names>; cctao cannot tell whether one is another name SwiftLint accepts for <check>, so files under <folder>
    may not be checked for it`, the names in the config's order. engines reports the entries with the rule's run,
    as it reports skipped files.
    - **A refusal outranks an entry** (ADR 0140). A subfolder config that names the check by its identifier, that
      brings in a `child_config` or `parent_config`, or that cctao cannot read or parse is refused: the rule is
      Failed before SwiftLint runs, listed under `failed` with that why (exit 5), and gives no `uncertain` entry, so
      nothing about it reads as clean. Entries come only from a rule whose run finished. A rule with a `config` is
      run with `--config`, which drops the subfolder configs, so it gives none.
    - **An entry never reads as passed** (ADR 0140). The exit code stays the result of what was checked, as above.
      The entry shows in the text and in `--json` alike, `counts.uncertain` counts it, and cli's next-step line at
      exit 0 names the uncertain entries instead of `nothing to do` (SPEC-cli WO-cli-3). cctao reports no count of
      passed rules, so none can include it.
  - **A changed file git gives no added lines** (ADR 0109; Added lines, below). Under `--base` in the added-lines
    mode, a file that `changes` lists as changed and not added since the base, that has no added range, and that
    holds a finding of the head's run gives one entry per rule with such a finding. Those findings are dropped as
    before. A file changed or renamed counts, a rename or a mode change alone included: git gives a `-diff` file no
    added lines whether or not it was also renamed, so cctao cannot tell a bare rename from an edited one. An added
    file gives none (it is wholly added, above), and a deleted file gives none, for the change check as well: no
    head file is left to cover, and no added line can be hidden in it. A rule
    out of play (covers nothing, or not applicable) gives no entry: its outcome already says it checked nothing. The why is `git gave this changed file no added lines (a
    .gitattributes -diff, binary or diff= driver, only removed lines, or a rename or mode change alone), so this
    rule's findings in it were dropped as on untouched lines`. For a git rule's change check
    (SPEC-scripted-checks), each such file the rule covers gives one entry, with the why `git gave this changed file
    no added lines (a .gitattributes -diff, binary or diff= driver, only removed lines, or a rename or mode change
    alone), so the change check saw none in it`. report builds the first when it filters by added lines; engines
    reports the second with the git rule's run.
  - **Interface:** `report::Uncertain { rule: String, engine: rules::Engine, path: rules::RelPath, why: String }`
    (Debug, Clone, PartialEq, Eq, Serialize) is one entry. cli adds the engines' entries to a built report with
    `Report::with_uncertain(self, Vec<Uncertain>) -> Report`, which appends to `uncertain`, sets
    `counts.uncertain` and changes nothing else. Entries are sorted by path, then rule.
- **`overrides_in_force`** (ADR 0141, ADR 0144): `[{"setting": "<name>", "file": "<path>"}]`, always present, `[]`
  with none. Each entry is a refusal setting set to `true` in a place cctao trusts, with the file it came from: the
  rule file's `[refusal_overrides]`, or the user's config's when that config is trusted (SPEC-cli, Each refusal cctao
  imposes has its own override). An override is not an exception: it is not in `exceptions_in_force`, and the
  counts line is unchanged. Text prints one line per entry after the `uncertain:` lines, `override in force:
  <setting> (<file>)`. An entry never sets an exit code. Entries are sorted by setting, then by
  file, so the same input gives the same report.
  - The file is named as cctao found it, not resolved (Coord-cli #18376). For the rule file this is the path the
    check's Problems and its `next:` line already name: `--rules` joined to the current folder as given, a `..`
    kept, or `tao.toml` at the git top. For the user's config it is the path selected under the home folder's
    variable (SPEC-cli, Home config): `.code-chi/cctao.toml` or, on fallback, `.config/cctao/config.toml`.
    Resolving links for trust does not change the name in the text or the JSON `file` field.
  - **Interface:** `report::OverrideInForce { setting: String, file: String }` (Debug, Clone, PartialEq, Eq,
    Serialize) is one entry. cli adds the list with `Report::with_overrides(self, Vec<OverrideInForce>) -> Report`,
    which sets `overrides_in_force` and changes nothing else.
- Order: findings sorted by path, line, col, rule. Same input, same report (safe to repeat, mission 7).

## WO-report-2: exceptions
- Each finding: `RuleFile::exception_on` (the finding and the report's day, UTC) → silenced, else kept.
- **An approval that is not verified silences nothing** (milestone tao 10, ADR 0012; SPEC-rules WO-rules-10). cli
  hands report each exception it checked, with its verdict. That happens only under `--base`, with `[approvals]` in
  the base's or now's rule file. An exception checked and not verified covers no finding. Its findings come back as
  findings, as an expired exception's do, and it is listed in `unverified`:
  `[{"rule", "path", "what", "expires", "reason", "approved", "why"}]`, the exception's own fields and the verdict's
  why, in rule-file order. `counts.unverified` is its length. Text prints one line per entry after the `expired:`
  lines, `unverified: <rule> <path> (<why>)`, and the counts line ends `, U unverified`, `0` included.
- An exception both past its `expires` day and not verified is in both lists, `expired` and `unverified`, and in
  both counts. Each list has its own test, and neither takes out the other's entries. It silences nothing either way.
- A watch rule's exception that is not verified is listed in `unverified` and counted in `counts.unverified`, as a
  watch rule's expired exception is in `expired` (WO-report-5). It is a fact about the rule file, not an outcome of
  the rule. Its findings are still set apart, since they are the watch rule's. No exit code comes from it: cli's
  `exit_code` reads neither list.
- `approvals` (JSON, always present): `{"by": "author"|"signature"|null, "checked": true|false}`. `by` is the
  governing `[approvals]` (the base's, else now's; null without one). `checked` is true when cli checked approvals
  on this run: a base given and a `by`. Without a base, nothing is checked, and `checked` says so.
- `exceptions_in_force` still counts every exception not past its date, unverified ones included: it says what the
  rule file holds, plus each `settings_silenced` entry (SPEC-engine-settings), which says what the engine settings
  turned off.

## WO-report-3: new violations only (Done 2)
With a base, the report keeps what the change caused, in one of two modes. **The comparison** is the default:
`cctao check --base <rev>`. **Added lines** is the named mode for a repository taking cctao up gradually:
`cctao check --base <rev> --added-lines` (SPEC-cli WO-cli-1). The report's `base_mode` says which ran:
`"compare"`, `"added_lines"`, or null without a base. The base filter runs where it runs today: after the run,
before the exceptions (WO-report-2), so a finding it drops is neither kept nor silenced. Milestone tao 10, ADR 0011.

### The comparison (the default)
- **What it answers:** the findings the change caused, wherever they sit. That includes a finding on an added line,
  a finding on an unchanged line (a changed declaration breaks an unchanged caller), and a finding with no line. A
  finding already true at the base is not reported, even on a line the change moved.
- **Its inputs:** the head's findings, from the run on the working tree as today, and the base's findings, from the
  same rules run on the base commit (SPEC-engines, WO-engines-base-run; cli runs it, SPEC-cli WO-cli-1).
- **Which rules are compared:** every rule with at least one finding at head, except the change rules. A change
  rule's engine judges the change against the base itself (the `git` entry, and ast-grep's count mode,
  SPEC-scripted-checks and SPEC-baseline), so its findings are kept as they come, at any line or none. A rule with no
  finding at head has nothing new to report and is not run on the base.
- **A finding's key:**
  - with a line: its rule, its path, the text of its line with the white space at both ends removed, and its `what`
    with each run of the digits 0-9 read as one `#`;
  - with no line: its rule, its path, and its `what` exactly as written.
  - The head's line text is read from the working tree. The base's is read from the base commit's file at a
    changed path (one the Repo's `changes` from the base names, or one whose working-tree read gives
    `FileError::Link`, both below), and from the working tree, as the head's is, at any other path (ADR 0148). `changes` compares the base with the working tree, so a path it does not name is one git calls
    unchanged, and nothing in it is new. The two reads differ only where git calls a file unchanged while its
    working-tree bytes differ from the base's: a content filter (an `ident` `$Id$` line, LFS, a smudge filter), or
    an entry marked skip-worktree or assume-unchanged. There the working tree's text stands, as git's diff and the
    house rule's change list already have it.
    - `changes` names a path when it lists the path itself, a folder above it, or the path as a rename's old path
      (Renamed from). A folder swapped for a link is listed as the folder alone (`tests/no_follow.rs`, the
      linked-folder base row), so each file the base held under it is read at the base, and its findings stay new.
      A renamed file's base finding sits at the old path. That path is read at the base, so the finding keys by the
      old file's text under the path the head names (below). Without the read, the renamed file's findings would
      come out new.
    - A path whose working-tree read gives `FileError::Link` is read at the base as a changed path, whatever
      `changes` says. `Files::read_no_follow` gives it for a link on the way, and also for a file standing where a
      folder should be (the Files contract), which takes the base read too. On macOS and Linux git names a folder swapped for
      a link as a type change, but on Windows, with `core.symlinks` off, git follows a junction and names nothing.
      This rule gives the same swap the same result on every OS: the link reads as empty text at the head against
      the base's real text, so its findings are new (`tests/no_follow_windows.rs`, the file-under-a-junction row).
      The head read is already made, so a path that reads cleanly costs no git call. Each linked path costs one
      base read, which can fail as `ReportError::Vcs` like any base read. A link unchanged since the base still
      reads as empty text on both sides, since the base read of a link, or of a path under one, gives no bytes.
    - An unchanged path's base text is the head's text for the same path, from the same working-tree read. When
      that read gives no bytes for any reason other than a link (it fails, or the path lies outside the top), both
      sides have empty text and the keys meet. No base read is made for an unchanged path, since a base text
      against an empty head text would make every head finding in the file new, which is the false finding ADR
      0148 removes.
  - A line past the file's end has empty text. The text is compared as bytes, a line ending `\r\n` read without its
    `\r`.
  - A file with no bytes to give has empty text:
    - at the head, any file `Files::read_no_follow` does not read: a link, a file under a linked folder, a folder,
      a missing file, or a read that fails;
    - at the base for an unchanged path, any of those but a link or a file under a linked folder, which are read at
      the base as changed paths (above);
    - at the base for a changed path, any path `Repo::read_no_follow_at_revision` answers with no bytes: a link, a
      nested repository (a gitlink), a folder, a path under a link, or no file there.
  - A base read that fails is not empty text: it is `ReportError::Vcs`, and the comparison gives no findings (ADR
    0138; only the base files a key needs at changed paths are read at the base, both kinds, ADR 0148).
  - **Neither side follows a link** (ADR 0064, ADR 0080), so a link is a file that cannot be read on both sides and
    its findings' keys meet:
    - the head is read through `Files::read_no_follow` under the repository top, which follows no link at any part
      of the path below the top. A finding in a link, or in a file under a linked folder, has empty text;
    - the base is read through `Repo::read_no_follow_at_revision`, which gives the bytes of a file only. A link at
      the base (git stores the link, not its target), a nested repository, a folder, or a path under a link has
      empty text. git holds nothing under a link, so a file the head reaches through a linked folder has none at the
      base either.
  - A base finding's path is read as the head names it: when the Repo's `changes` from the base lists a path as
    Renamed from it, and the old path is gone from the working tree, the key takes the new path. The old path is gone
    only when `Files` finds nothing there (NotFound). Anything else there, a link included even when it points
    nowhere, a folder on the way that is a link, or a read that fails another way, leaves the path in place, so the
    rename is not applied and its findings count as new (ADR 0064). A copy (the old path still there) keeps its own
    path, so a copied file's findings are new, as under added lines.
- **Which are new:** for each key, the head's findings beyond the base's count of that key. A key the base lacks
  makes every head finding with it new. When some of a key's head findings are new and some not, those on lines
  added since the base (the Repo's `added_lines`) are taken as new first, then the last ones in the report's order.
- **Why this key:**
  - Line numbers move with every edit above a line, so the line's text, not its number, says which finding is which.
  - A measure in a message moves with every edit near it (`too complex (12 > 10)`, a file's line count), and the
    problem is the one the base had; so digits are read as `#`. A name in the message is kept, so a different unused
    import on the same line is new.
  - A finding with no line has only its message to tell it apart, so it is kept exactly. An advisory id in
    cargo-audit's message stays exact.
- **Limits (OUTPUT.md states them):**
  - a reworded line keeps no tie to its old finding, so an old problem on an edited line is new, as under added lines;
  - two findings of one key in one file are told apart by count and the rule above, not by place;
  - an engine that reads installed dependencies (ESLint's plugins, PHPStan's `vendor`, Dart's package config) reads
    the head's on the base too (WO-engines-base-run), so a problem that only a dependency upgrade causes, at an
    unchanged line, is not new.

### Added lines (`--added-lines`)
The mode every `--base` ran before milestone tao 10, unchanged:
- The Repo's `added_lines(top, base, [])`, plus every untracked, not-ignored file as wholly added
  (`untracked_entries`), plus every file added since the base as wholly added (`changes` from the base, the paths
  whose kind is added; git gives a file added empty or binary no added lines). All three are asked through
  `ports.repo` at the repository top (`Repo::top`), so a subfolder rule file still covers the whole working copy. A
  finding is kept when its path (re-rooted to the repository top) is in that map and its line lies in an added
  range. A finding under an untracked `dir/` entry (a nested repository) counts as wholly added. A finding in an
  untouched line is dropped, not counted.
- **A stated limit** (ADR 0109): a text file that `.gitattributes` marks `-diff`, `binary` or `diff=<driver>` gets
  no added lines from git. So under `--base` its new findings are dropped as if its lines were untouched, and the
  git engine's change checks (SPEC-scripted-checks) see no added lines in it. ccvcslib's `added_lines` and
  `changes` take no option to set git's attribute source to an empty tree yet. When they pass it, this limit goes.
  Until then, each such file that held a dropped finding, and each one a git rule's change check covers, is listed
  under `uncertain` (WO-report-1; ADR 0137), so the drop is never silent.
- A finding whose engine is `git` is kept whatever its line: its check judged the change itself
  (SPEC-scripted-checks, WO-report-git-findings).
- A finding with no line, from any other engine, is kept when its file has at least one added line since the base,
  or is untracked or added since the base; otherwise it is dropped, so a file that only lost lines brings none
  (SPEC-engines-common, a finding with no line under `--base`;
  SPEC-scripted-checks, WO-report-no-line). A layer finding on a Cargo.toml and cargo-audit's on `Cargo.lock` are of
  this kind.
- This mode runs nothing on the base. Its limit, which OUTPUT.md states: a problem the change causes on an unchanged
  line (a changed declaration breaking an unchanged caller) is not reported.

### Both modes
- A base that does not resolve (`rev_parse` None) is an error for cli to report, never an empty report.
- `cctao baseline test` judges each change case (an `only_with_base` rule's case) by the comparison, the default of
  `cctao check --base`: the rule runs on the case's folder once its base is committed and before its change is
  written, then again after; `keep_caused` compares the two. A case's base holds the passing files (the failing
  case) or nothing (the passing case). A run on the case's base that ends failed or not available makes the case
  broken, with that why.
- The telemetry record (WO-report-6) takes the findings the run's mode kept, and its line carries the mode
  (SPEC-cli WO-cli-5).

## The engines entry (2026-12-10; ADR 0031)
- cli hands report, for each engine that ran, its name, its version and `tested`, a bool: false when the version is
  in no line engines tested, newer or older, or cannot be read (SPEC-engines-common, Newer than tested warns and
  runs; Older than tested warns and runs too, ADR 0041), else true. report takes it as given and needs no dependency
  on engines.
- JSON: `engines: [{"engine": "<name>", "version": "<version>", "tested": <bool>}]`. Text: ` (untested)` after the
  version in the `engines:` line when `tested` is false.

## WO-report-4: text form
- `render_text(&Report) -> String`: one block per finding:
  `<path>:<line>[:<col>]  <severity> <kind> <rule>[  owner <owner>]` / `  <what>` / `  fix: <fix>`, then, when the
  rule has either, `  use: <library>[; see <sample>]` or `  see: <sample>` (ADR 0072); a finding
  with no line (cargo-audit's on `Cargo.lock`) starts `<path>` alone, with no line or column; then one line per
  not-available and failed rule; then the `engines: ...` line, each engine that ran with its version, as
  report-k1174 prints it (SPEC-baseline WO-report-baseline). An engine that ran is one cctao found and probed for
  its version, whatever its rules came to; an absent engine (not on PATH, no adapter in this build) is left out and
  shows only in not_available (cli-engines-ran). An engine whose version is untested (newer, older or unread) shows
  ` (untested)` after its version there (The engines entry, below). Then the counts line
  (`N findings (E error, W warning; S security), X silenced, K exceptions in force, A not available, F failed,
  P not applicable, C covers nothing, Y expired, U unverified, Q uncertain`, as `render_text` prints it
  (crates/report/src/build/render_text.rs); `U unverified` since milestone tao 10, WO-report-2; `Q uncertain` since
  ADR 0137, WO-report-1).
  The four nouns in it agree with their count: `finding`, `error`, `warning` and `exception` take no `s` when the
  count is 1 and take one otherwise, 0 included (`1 finding (1 error, 0 warnings; 0 security), ..., 1 exception in
  force, ...`). Every other word, the order and the JSON keys stay as they are.
  The closing next-step line is cli's.
- **Not-applicable rules in text are a count only** (in place of one line per rule): the
  text prints no `not applicable:` line. The counts line carries `P not applicable` where it stands today (after
`F failed`, before `C covers nothing` and `Y expired`), always printed, `0` included, so a
  rule that checked nothing still shows in the output an agent reads by default. The list stays in `--json`
  (`not_applicable`, unchanged) and in `cctao rules` (SPEC-cli, WO-cli-rules-not-applicable). Why: a repository that
  takes a set lists one line for every rule of a language it does not hold; on a one-file Python repository taking
  standard@1, 39 of 55 lines were these, and the output was 1,212 tokens against 487 of raw engine output, saving
  nothing. Done when the text has no `not applicable:` line and, on that repository, `cctao check` prints
  less than the engines' raw output (the tokens-saved line shows a saving above 0).
- The other lists keep one line per entry: `covers nothing: <rule> (<engine>)` (exit 6, the repository's own rule
  to fix; never a rule whose why is "no file of the rule under the paths given": that rule, own or baseline, is
  listed under `not_applicable` with that why and does not count toward exit 6; SPEC-engines, No file under the
  paths) and `expired: <rule> <path> (expired <date>)`, each with its count in the counts line.

## WO-report-5: watch rules (Tao plan step 4.2; CHARTER-tao, always true 7)
- A rule whose severity is `watch` (SPEC-rules WO-rules-9) runs as any rule does. Every outcome of it is set apart
  before the report is built: its findings, kept or silenced, its not-available or failed outcome, and its place
  among the covers-nothing or not-applicable rules. None of them reaches `findings`, `silenced`, `silenced_by_rule`,
  `not_available`, `failed`, `covers_nothing`, `not_applicable` or `counts`, in text or JSON. So no exit code comes
  from a watch rule, an absent or failed engine included, since cli's `exit_code` reads only those lists. Its
  outcomes go into the telemetry record alone (WO-report-6).
- With `--base` a watch rule's findings go through the base filter, as every rule's do (WO-report-3).
- Exceptions stay counted as the rule file's. `exceptions_in_force`, `expired` and `unverified` count every
  `[[exception]]`, a watch rule's included; `exceptions_in_force` also counts a watch rule's `settings_silenced`
  entries, whose `n` goes to the telemetry record alone (SPEC-engine-settings).
  They say what the rule file holds, and an exception past its date or with
  an approval that does not check out must show (CHARTER-tao, always true 4; WO-report-2). A watch rule's finding
  that an exception covers counts in that rule's `silenced` in the record, never in the report.
- As built (develop e6debc1): a rule is watch when its `Rule.severity` in the rule file is
  `Severity::Watch`, read over `RuleFile::rules_in_order`, so a not-applicable rule counts too; an outcome whose id
  the file lacks is not watch. It is set apart after the exceptions and after the record is taken. `out_of_play` is
  unchanged and still returns watch rules, for `cctao rules`.
- The `engines:` line and the report's `engines` keep an engine that ran only watch rules: the line
  names what ran, whatever its rules came to (WO-report-4), never a finding, and the telemetry line, where the watch
  findings go, needs that engine's version.

## WO-report-6: the telemetry record's rules (Tao plan step 4.1; CHARTER-tao, what it does 7)
- Tao's findings are treated as data collected as telemetry for the repository they were found in. report gives
  the record's `rules` list; cli adds the run's own fields and writes the line (SPEC-cli WO-cli-5). report writes
  nothing, and reads the clock only for the report's day (`ReportPorts`).
- Built from the rule file and the same outcomes the report is built from, after the exceptions and, with a base,
  after the base filter (WO-report-3). One entry per rule the run selected (after `--kind`), watch rules included, in
  rule-file order (`RuleFile::rules_in_order`, so a set's not-applicable rules keep their place). In a run every
  selected rule has an outcome (engines runs every rule it is given); a rule handed in with none fits no state and is
  left out:
  `{"rule", "engine", "severity", "state", "why", "findings": [{"path", "line", "what"}], "silenced"}`.
  As built: `Report.record: Vec<RuleRecord>`, `#[serde(skip)]`, so `--json` is unchanged;
  `RuleRecord`, `RuleState` and `RecordFinding` are public, and cli writes the list (SPEC-cli WO-cli-5).
  - `severity`: `error`, `warning` or `watch`, after the rule file's overrides, as rules' `Severity::name` gives it
    (report's own severity_name is gone).
  - `state`: `ran` (the engine ran, with findings or none), `not_available`, `failed`, `not_applicable` or
    `covers_nothing`. A rule the report sets aside as not applicable or covering nothing has that state, whatever its
    engine came to, as the report itself decides it; any other rule takes the state of its first outcome.
  - `why`: for `not_available` and `not_applicable`, the report's why; for `covers_nothing`, the engines' no-file why
    handed in with the rule (the report's own covers-nothing list carries none); null for `ran` and `failed`.
  - `findings`: the rule's kept findings, in the report's order: `path` relative to the rule file's folder, `line`
    (null when the engine gives none), `what`.
  - `silenced`: how many of the rule's findings an exception covered.
- The record carries no fix text, library, sample, owner or column: those belong to the rule and the rule file, which the commit holds.

## Tests (rule 11)
- ZUT: exception matching into silenced; the base filter on a given added-lines map, with a git finding at any line
  and a finding with no line on a file with and without an added line; ordering; counts; text form.
- ZUT, watch (WO-report-5): a watch rule's finding, silenced finding, not-available, failed, covers-nothing and
  not-applicable outcome each reach no list and no count, text and JSON; an exception of a watch rule still counts in
  force, past its date in expired, and not verified in unverified.
- ZUT, the record (WO-report-6): each state with its why; rule-file order with a set-aside rule in its place; a watch
  rule's findings and silenced count; with a base, only the findings the base filter keeps.
- ZIT: the base filter on a throwaway repository with one violation committed at base and one added after (and one
  in a new untracked file); a finding with no line on a file added empty, on a new file with lines, and on a file
  that only lost lines.
- ZUT, approvals (WO-report-2): an exception given as not verified covers no finding and is listed in
  `unverified` with its why, in text and JSON; a verified one silences as before; one past its date and not verified
  is in both lists and both counts; `approvals` with and without a check; the counts line's `U unverified`, `0`
  included.
- ZUT, the comparison (WO-report-3): given head and base findings with their line texts, the renames and the added
  lines (`keep_caused`'s pure part): a finding the base lacks on an unchanged line is new; a base finding on a moved
  line is not; a message whose digits changed is not new, and one whose name changed is; with no line, a `what`
  the base lacks is new and a same `what` is not; a renamed file's old finding is not new, and a copied file's is;
  three head findings of one key against one at the base give two new, those on added lines first, then the last;
  a change rule's findings are kept as they come.
- ZIT, the comparison, on a throwaway repository with a real base commit: a base finding on a line moved by an
  insertion above is not reported; a line of a changed file read from the base commit's file and from the working
  tree, a `\r\n` line included; an unchanged file with an `ident` attribute and a `$Id$` line, with a finding on
  that line at both sides, gives no new finding (ADR 0148).
- ZUT, base reads (`keep_caused` with the fake Repo, ADR 0148): a base file a key needs is read at the base only at a
  changed path, one `changes` names or one whose working-tree read gives `FileError::Link`; an unchanged path takes
  the working-tree text, and the fake's `read_no_follow_at_revision` is not asked for it.
- ZIT, links (`tests/no_follow.rs`, ADR 0080), on a throwaway repository: a finding in a link that is unchanged
  since the base is not new, since both sides read it as empty text; a finding in a file under a linked folder has
  empty text; a rename whose old path lies under a linked folder is not applied; a path that is a folder at the base,
  and one that is a nested repository (a gitlink) at the base, read as empty text there (A finding's key, the base
  side).
