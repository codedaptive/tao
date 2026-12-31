# SPEC cli (2026-11-17)

Governed by: CHARTER-tao.md (what it does 7; always true 7) and MISSION-temperare-2026-11-16.md (Must match 1, 2,
5, 7, 8, 9; Done 1-10; Open 2, settled by WO-cli-4) and SPEC-rename (Tao step 5: the program
is `cctao`, the default rule file `tao.toml`). Depends on procio, rules, engines, report, and
ccvcslib for every git question (cli-ccvcslib, develop ea34550; pinned at v0.6.2 since develop d932f45).
`cctao baseline test`'s runner makes, stages, commits and diffs each case repository through ccvcslib's
`make_repository`, `stage_all`, `commit_index` and `added_lines`, no hook run (baseline_world_real.rs, develop
7269194). The binary `cctao` (develop 950c9cd). Reads its session from `CCTAO_SESSION`, else the codeteam name `CODETEAM_SESSION`, kept working, and only for
the tokens-saved count and line (SPEC-savings): with neither set, cctao checks exactly as it does with one set.
Public output names `CCTAO_SESSION`, never `CODETEAM_SESSION`. Between runs it keeps two logs it never reads, the
savings log (SPEC-savings) and the telemetry file (WO-cli-5), and one store it does read: a session's run keys
(SPEC-savings, Once per session), written only when a session is set. All three are bounded, `cctao state`
shows where they live and what they hold, and `cctao state off` stops all three (WO-cli-state).

## WO-cli-1: commands
- `cctao check [--rules <path>] [--base <rev> [--added-lines]] [--kind quality|security] [--json] [<path>...]`
  - Rule file: `--rules`, else `tao.toml` at the git top level (ccvcslib's `working_copy_root`, through
    `git_toplevel`). Not in a git repository, a top git cannot give (a path that is not UTF-8), or no rule
    file: usage error with the fix.
  - **`--rules` takes a regular file** (ADR 0140). It may lie outside the repository. A path that is not a regular
    file (a folder, a pipe, a socket, a device) is refused before anything is read from it, as a rule file cctao
    cannot read: one Problem with no position, `cannot read <path>: <why>`, fix `Pass the path of a readable
    tao.toml.`, exit 2 (cli parse_rule_file_at, through `Files::read_text`). A link to a regular file is read as that
    file.
  - Rules: all, or `RuleFile::rules_of_kind` when `--kind` is given. `cctao check --kind security` with no `--base` is
    the security rules alone over the tree (mission 9).
  - `<path>...` limits the files checked; none means the whole tree. Since milestone tao 10 it limits the work too:
    each engine that can be given paths runs on them alone, and a rule with no file under them is not applicable
    (SPEC-engines WO-engines-narrow; ADR 0014). Each `<path>` is resolved against the current
    folder and made relative to the rule file's folder, with no `.` and no trailing `/`; the rule file's folder
    itself means the whole tree; a path outside it is exit 2 with the fix. A `..` is resolved as text, before any
    link is followed: `a/link/../b` is `a/b` (ADR 0140).
- **Arguments** (ADR 0140), in every command. An argument that is not valid UTF-8 is a usage error, exit 2, naming
  its place; no character in it is replaced. There is no `--` separator: a path that starts with `-` is written
  `./-name`.
  - Runs `engines::run_rules`, then `report`, prints text or `--json`.
  - **Skipped files** (ADR 0042, ADR 0048, ADR 0150): `cctao check` lists each file an engine could not read, and on
    a narrowed run each tracked file under the paths that is not in the working tree (SPEC-engines), under `skipped`
    (SPEC-report WO-report-1; `--json`: `skipped` and `counts.skipped`; text: `skipped: <path> (<rule>): <why>`),
    from the head's runs only: under `--base` the base run adds none. A skipped file never changes the exit code.
  - **Uncertain coverage** (ADR 0137): `cctao check` lists under `uncertain` each place where a rule ran but cctao
    cannot tell whether its check was applied (SPEC-report WO-report-1; `--json`: `uncertain` and
    `counts.uncertain`; text: `uncertain: <path> (<rule>): <why>`, and `Q uncertain` in the counts line). The
    entries come from the head's runs only. An entry never changes the exit code.
  - **Engine version warnings** (SPEC-engines-common, Newer than tested and Older than tested; ADR 0048): the newer,
    older and unreadable-version warnings go to stderr, one per engine, only for an engine that ran (`cctao check`,
    `cctao baseline test`) or that `cctao rules` found. An engine that ran on no file gives none.
  - **`--base <rev>`** reports what the change since `<rev>` caused, by the comparison (SPEC-report WO-report-3;
    milestone tao 10, ADR 0011). cli runs the rules on the working tree as `--base` ran before the comparison: the
    base is handed to engines, so the `git` entry and `only_with_base` rules run (SPEC-baseline, `only_with_base`).
    This is SPEC-report WO-report-3's head run, "the run on the working tree as today". Then it takes the rules
    with at least one finding there, leaving out the change rules (the `git` entry and ast-grep's count mode), and
    runs them on the base (SPEC-engines WO-engines-base-run) with the same `<path>` arguments. Then it hands report
    both sets of findings. A rule whose run on the base ended other than in findings:
    - not applicable or covering nothing there (its paths hold no file at the base) has no base findings, so every
      head finding of it is new;
    - failed or not available there is `Failed` in the report, with no code and the stderr `on the base <base
      commit id>: <the base outcome's why or stderr>`. So it is exit 5, and never compared against nothing.
      Its `errors` (SPEC-rules) are the base outcome's `errors`, each line unchanged. When there are any, one line
      `on the base <base commit id>:` comes first, so the lines the report keeps uncut say where they came from even
      when the stderr tail drops the stderr's first line (ADR 0130). A base not-available, and a base failure with
      no errors, has empty `errors`.
    - **The rule file must be in the repository** (creator #7661, item 5; built after the stop lifts): under
      `--base`, a `--rules` file whose folder is in no git repository is a usage error, exit 2, before anything
      runs: `the rule file <path> is not inside a git repository; --base compares commits of the repository the
      rule file is in`, with the fix `Put the rule file inside the repository, or run without --base.`. It replaces
      the bare `git could not find the repository top`.
  - **Approvals under `--base`** (milestone tao 10, ADR 0012; SPEC-rules WO-rules-10). When the base's rule file or
    now's has `[approvals]`, cli reads the base's rule file, as `--loosened` does, with one difference (ADR 0023).
    A base with no rule file is read here as an empty one: the change brings every exception, and now's
    `[approvals]` governs. `--loosened` refuses that base (exit 2, `no rule file <name> at base '<rev>'`), since it
    has no rules to compare. For each exception the change
    brings, it finds the commit that made it and checks its approver. The commits come from ccvcslib's
    `commits_between(base, HEAD)`, the rule file at each from `file_bytes_at_revision` (exactly as stored:
    `file_at_revision` would replace bytes that are not UTF-8), and authors from `commit_details`; signatures from
    `commit_signature` (ccvcslib v0.5.0 and later; SPEC-rules WO-rules-10). Each verdict goes to report (SPEC-report
    WO-report-2). This holds in both `--base` modes. A git error here is exit 2 with git's words, as a
    base that cannot be read is.
  - **`--added-lines`**, given with `--base`, runs the added-lines mode instead (SPEC-report WO-report-3, added
    lines). Nothing runs on the base. Given without `--base` it is exit 2, with the fix `--added-lines needs --base
    <rev>`.
- `cctao rules [--rules <path>] [--json]`: reads and checks the rule file; lists each rule (id, engine, kind, severity,
  scope, its own availability: `engines::rule_availability_in`, SPEC-engines) and the exceptions in force. Problems print as `file:line:col  what  fix`.
  A watch rule is listed as any rule, with severity `watch`: `cctao rules` shows what the rule file holds, never a
  finding.
- `cctao rules --loosened --base <rev>` (SPEC-baseline, What a change loosened): since milestone tao 10 (ADR 0012)
  every loosening carries `who`, and a checked exception carries `approval`. cli finds both through ccvcslib, as above
  for `--base`, and reads the bytes of each file a rule's `check` or `config` names at the base
  (`file_bytes_at_revision`) and now, for `check_file_changed` and `config_file_changed`. An absolute path
  inside the repository is accepted: cli makes it relative to the rule file's folder and reads it as that path, at
  the base and now. A file outside the
  repository (above its top, or an absolute path elsewhere) has no copy in git at the base. So cctao cannot say
  whether it changed, and saying nothing would be a clean answer it cannot give. Such a file is exit 2,
  as any git error reading a rule's file at the base is. The error names the rule, the file and git's words, with
  the fix `Keep each file a rule's check or config names inside the repository, or leave --loosened out.` In text
  `cctao rules` also prints `approvals: by <by>`, or `approvals: not checked (no [approvals])`, as its last line,
  after the exceptions expired (ADR 0023).
- **WO-cli-rules-not-applicable:** `cctao rules` lists the rules that are not applicable here, with
  the why `cctao check` would give, since `cctao check`'s text now gives them as a count only (SPEC-report WO-report-4).
  - Which: every rule the rule file sets aside (a required param not given, with its why), and every rule whose
    paths hold no file it checks in the rule file's folder, judged as `cctao check` judges it before any engine runs
    (the same tracked and untracked listing and the same whys: "its paths match no file in the rule file's folder",
    "no file its engine checks"). No engine is run. An `only_with_base` rule with no file is listed with its no-file
    why, since `cctao check` never runs it either way; one with files is left
    out, since it applies whenever a base is given and `cctao rules` takes none.
  - Text: after the rules, `not applicable (P):`, always printed, `(0)` included, then one line per rule in rule-file
    order: `  <rule>  <engine>  <why>`. JSON: `not_applicable`, a list in the report's entry shape
    (`{"rule", "engine", "why"}`), and its count `rules_not_applicable` = P, as `exceptions_in_force` and
    `exceptions_expired` count the listing's other lists.
  - The `rules (N):` list is unchanged: a rule set aside for a param is not in it today (`RuleFile::rules` leaves
    `not_applicable_rules` out) and shows under `not applicable` only; a rule with no file is in both, its own line
    keeping its own availability.
- `cctao state [--json]`, `cctao state off`, `cctao state on`: what cctao keeps between runs, and the switch that
  stops it (WO-cli-state).
- `cctao config relocate`: move the user's legacy config to the Code Chi folder (Home config below).
- `cctao import ruff [--rules <path>] [--dry-run | --restore]`: moves the project's ruff settings into the rule
  file, or puts them back (SPEC-engine-settings).
- `cctao stats [--since <period>] [--json]`: the tokens saved, per repository and in total, from the savings log
  (SPEC-savings, cctao stats).
- `cctao --version`, `cctao help`.
- **`--help` and `-h` on every command** (creator #7661, item 6; built after the stop lifts): `cctao <command>
  --help` prints that command's lines of `cctao help` and exits 0, running nothing else, whatever other flags are
  given. It is never `unknown option`. `--version` and `help` are commands here too: `cctao --version --help` prints
  the `--version` line. The output is those lines alone, as `cctao help` prints them, with no header of its own.

## WO-cli-2: exit codes (exit 6 added by SPEC-baseline, WO-cli-baseline). The first that applies wins.
| Code | Meaning |
|---|---|
| 2 | usage error, rule file problem, not a git repository, base does not resolve, the report cannot be written (WO-cli-3) |
| 1 | at least one kept finding of kind `quality` and severity `error` (the refusal) |
| 5 | an engine failed |
| 3 | a rule not available (mission 5) |
| 4 | the only kept error findings are `security` (mission 9: never the refusing code) |
| 6 | a repository's own rule covers nothing (SPEC-baseline: its paths hold no file its engine checks) |
| 0 | none of the above (warnings alone, or clean) |

A watch rule sets no code, whatever it came to, an absent or failed engine included: report keeps every outcome of
it out of the lists `exit_code` reads (SPEC-report WO-report-5).

**Output that cannot be written, every command** (ADR 0081). `cctao check`'s report is in WO-cli-3. Each other
command (`rules`, `state`, `config`, `stats`, `help`, `--version`, `install`, `uninstall`, `import`, `baseline test`) writes
its stdout and flushes it too. When a write or the flush fails, it writes the same line,
`cctao: cannot write the report: <error>`, to stderr, and exits 2 in place of the code it would have given. Its own
codes (install's exit 1, say) are for its own failures; this one says only that its output was lost. What the
command already changed on disk stays changed. When stderr cannot be written either, the exit is still 2.

**Control characters are shown escaped, every command** (ADR 0099). Much of what cctao prints comes from outside
it: finding text, paths, rule ids, reasons and approvers from a rule file, engine stderr and version words, the git
author and signer. Any of it can hold a terminal control sequence.
- Everything cctao writes to stdout and stderr goes through one escape at the point it is written.
- What is escaped: every control character other than tab and line feed. That is U+0000 to U+001F except U+0009 and
  U+000A, then U+007F, then U+0080 to U+009F. Each is written as `\u{<hex>}`, the code in lowercase hex with no
  leading zeros (an escape character is `\u{1b}`, a carriage return `\u{d}`). Every other character is written as
  it is.
- Bytes that are not valid UTF-8 are shown as U+FFFD, the replacement character, in plain output. `--json` output
  passes the writer byte for byte.
- cctao's own text holds no other control characters, so only outside text changes.
- `--json` output does not go through that escape (ADR 0105): `\u{<hex>}` is not JSON. It holds no raw control character
  either. Inside a JSON string, U+0000 to U+001F are written as JSON writes them, and U+007F and U+0080 to U+009F as
  JSON's `\u007f` to `\u009f` escapes. A JSON reader gets the same string back, so every field stays exact; only the
  bytes of those characters change.
- Files cctao writes (the telemetry file, the savings log, the install record, imported settings) are not
  terminal output and are not escaped this way.
- Tests: a finding `what`, an engine's stderr and a rule-file reason, each holding ESC, CR, BEL, DEL and U+009B, print
  escaped in text. In `--json` the same `what` holds no raw byte of ESC, CR, BEL, DEL or U+009B, and parses back to
  the string the engine gave.

## Engine worker allowance (1.3.x, ADR 0153)

`CCTAO_JOBS` is an optional environment setting for `cctao check` and `cctao baseline test`. It needs no
session, home setting or rule-file key. The allowance is per engine invocation, not a limit on the number of
rules or on the whole process tree.

- cli reads the setting once per command and passes the allowance to engines as plain data (SPEC-layers, The
  environment is data). A positive decimal integer `N` (ASCII digits, leading zeros allowed, no overflow of the
  platform's `usize`) requests `N` workers from each engine with a supported numeric control. An explicit caller
  setting wins, even if it exceeds `N` (SPEC-engines, Engine worker controls).
- Unset: leave all defaults and caller settings alone. Print no worker diagnostic.
- Invalid: empty, zero, a sign, whitespace, non-ASCII digits, other non-digits or overflow. Use the same behavior
  as unset, except for one line on stderr per command, not per engine, case or batch:
  `cctao: warning: CCTAO_JOBS must be a positive integer; using engine defaults`. Never echo the input.
- With a valid allowance, report each engine that did check work once on stderr, including under `--json`:
  `cctao: workers: <engine> limit=<count>` for a known limit within the allowance, otherwise
  `cctao: workers: <engine> unbounded (<reason>)`. Give the reason from the actual control used, including the
  requested count for an approximate control or the known caller count above the allowance. For several runs of
  one engine report the largest limit, or unbounded if any run was unbounded. A version probe alone is not a run.
  No worker line changes stdout, the JSON shape, findings, rule availability or the command's exit code.

Fixtures cover unset, valid and invalid input, including repeated runs with one warning, and a mix of controlled
and unbounded engines. Check the worker lines separately from the parsed JSON and the command's result.

## Home config (1.3.x, ADR 0152)

The user's config holds `state`, `savings_line` and the home settings under `[refusal_overrides]`. Tao owns their
validation, defaults and precedence relative to environment variables. It uses `ccutillib`'s `config-file`
feature with the absolute platform home as the directory and `cctao` as the product. It never searches the working
folder or its parents for this file.

- **Select one file.** Use `~/.code-chi/cctao.toml` (canonical). Only if absent, use `~/.config/cctao/config.toml`
  (legacy). Here `~` stands for `HOME` or, on Windows, `USERPROFILE` (SPEC-platforms). With neither file, use the
  defaults and show the canonical path as missing. With no absolute home, consult neither file; each command keeps
  its no-home and relative-home behavior.
- **Never merge.** Even an empty canonical file wins. A dangling link, a failed lookup other than absence, an
  unreadable or invalid file, or a failed trust check is not a reason to try the other file. Apply the existing
  error and trust rules to the selected file alone. Use that same path for reading, checking trust, reporting
  settings and writing the state switch. Resolve links for trust, not for the name shown. Reading never creates
  a config or its folders, rewrites either file or moves anything.
- **Policy stays separate.** `--rules` still wins over `tao.toml` at the git top. `settings_win`, engine settings,
  rules, exceptions, `[[override]]` and repository refusal settings stay with that policy. A repository cannot
  grant home permissions, nor can a home config lift a repository refusal. JSON formats stay the same. No state
  record or other tool's file moves.

### `cctao config relocate`

This is the only move. It takes no path, `--json` or other option. The usual `-h` and `--help` print help without
acting. It requires an absolute platform home and checks no repository. It moves only the legacy file to the
canonical name using `relocate_from`; it does not parse and reserialize the settings.

- A destination entry, even a link or an identical copy, means conflict. Report an occupied destination even if
  the source is missing. Never replace the destination, including when it appears during the move. On conflict,
  leave both entries alone and tell the user to compare the paths and resolve the conflict by hand.
- With the destination free, require a regular legacy file and ordinary folders below the home on both paths.
  Create the destination folder if missing. A link or Windows reparse point is not a movable file or folder;
  `config_through_link` authorizes a state edit, not moving a link or its target.
- On success the destination holds the source bytes, including comments and formatting, and the legacy name is
  gone. Print `relocated <legacy> to <canonical>` on stdout and exit 0.
- Bad arguments, missing or relative home, missing source, unsafe path, conflict or I/O failure: exit 2, giving
  the reason and fix on stderr. Name the affected paths when known. Keep the source if installation fails. If the
  destination was installed but removing the source failed (`SourceRetained`), say which path is now active
  (canonical) and which remains (legacy). Do not retry removal or roll back the installed file.
- Tests use disposable homes. Cover neither file, either alone, both with different settings, invalid or untrusted
  canonical with valid legacy, state edits and the path shown in text and JSON. Check that reads leave both paths
  alone. Cover help, byte-for-byte relocation, occupied target, missing source, unsafe links and retained source.

## Each refusal cctao imposes has its own override (ADR 0141)
Bob, through creator #15253: "every Code Chi tool-imposed rule that blocks an action needs a configuration override
specific to that rule, with defaults unchanged". A refusal is any rule cctao applies on its own account that blocks
an action: it fails a rule or makes one not available before or after its engine runs, refuses a command, or leaves
a file unwritten. A Problem in the rule file, a `check` or param the engine does not take, and an argument cctao
cannot read are not refusals. They are errors in what the user wrote, and the fix is to correct it. Nor is
`cctao rules --loosened` against a base with no rule file (WO-cli-1, Approvals under `--base`): with no base rules
there is nothing to compare, so it stays exit 2 naming the missing input, never a result made up, and has no setting
(ADR 0142). Nor are three reads that follow no link, since none of them fails a rule (ADR 0146). ShellCheck's list
leaves out a link, and lists its target itself when that target is in scope (SPEC-engines-common). The git engine
skips a changed path that is not a regular file, as git does. A finding's key reads a link as empty text on both
sides, so the keys still meet (SPEC-report).
- Each refusal has exactly one setting that turns it off, and no setting turns off more than one. There is no
  blanket bypass.
- With no setting set, cctao behaves exactly as it does without this section.
- The refusal's spec line documents four things: its default (on), the setting's name, where the setting is set
  (below), and its effect when set: what cctao does instead.
- The refusal's why names its setting, as `(override: <setting>)`.
- An override is not an exception. Every override in force is listed in the report on its own line, apart from the
  exceptions in force. The rule file stays the only home for an exception, and the exceptions count stays the count
  of exceptions.
- **Where a setting is set** (creator #17976). A setting is a key under `[refusal_overrides]`, set to
  `true`. The table is named apart from the rule file's `[[override]]` tables, which change a set's rule (SPEC-rules,
  SPEC-baseline) and turn off no refusal.
  - A refusal that guards a repository's own checks is set in that repository's rule file. This covers exceptions
    kept outside the rule file, code a repository could load, links, the command-line limit, counts that cannot be
    made, and engine set-up.
  - A refusal that guards the user's home folder is set only in the file selected under Home config above,
    the one that holds `state` and `savings_line` (WO-cli-state). A rule file that names such a setting under
    `[refusal_overrides]` has a Problem at the key, since a repository must not turn off a guard on the user's home.
  - The user's config counts only from a trusted place: the home folder's variable (HOME; USERPROFILE on Windows) is
    set and absolute, and the config file, with links followed, lies outside the repository being checked. When
    either fails, no setting in it applies and every default holds.
    - The repository being checked (ADR 0144). For `cctao check`, `cctao rules` and `cctao import ruff`, it is the
      git top of the current folder. With no git top, it is both the current folder and the rule file's folder, and
      the config must lie outside both. A command that checks no repository (`cctao state`, `cctao stats`, install
      and uninstall) asks only that the home folder's variable be set and absolute. With a home folder that is not
      absolute no config is read at all (SPEC-platforms). So `cctao check` prints only its line that nothing is
      kept, and no not-applied line. If the file has a `[refusal_overrides]` table, cctao
    says so once on stderr: `cctao: overrides in <file> not applied: <why>`.
  - A home folder that is not absolute cannot authorize itself. The refusals SPEC-platforms gives such a home (in
    `cctao check`, `cctao stats` and `cctao state`, and in install and uninstall) have no setting. The only place one
    could be set is the user's config, which that home cannot reach.
- Each refusal's own spec line gains its setting when the refusal is built or next changed.
- **The settings so far** (ADR 0144). Each is described at its refusal:
  - in the user's config: `records_through_links` (WO-cli-5), `install_record_through_links` (WO-cli-4) and
    `config_through_link` (WO-cli-state);
  - in a rule file: `ast_grep_rule_outside_folder`, `ast_grep_rule_through_links` and `ast_grep_rule_hard_linked`
    (SPEC-engines, ast-grep check path; ADR 0146).
- **Reading the settings** (ADR 0144). cli reads the user's config's `[refusal_overrides]` when the config is
  trusted (above). A key that is not a setting of the user's config, or a value other than `true`, gives one line on
  stderr, `cctao: <file>: [refusal_overrides] <key>: <what>`, and that key alone is not applied. A value `false` is
  the same as no key. A `refusal_overrides` that is not a table gives one line, `cctao: <file>: [refusal_overrides]:
  must be a table`, and no setting applies. The rest of the config still applies, so a bad table never turns
  recording back on or changes `savings_line` (Coord-cli #18183).
  - A setting lifts only the refusal of a link (on Windows a reparse point). The entry the link reaches must still be
    a regular file, or a folder on the way to one. A link that reaches nothing is still refused while its setting is
    set. That refusal's why has no `(override: <setting>)` ending, since no setting lifts it (Coord-cli #18183).
  - The rule file's `[refusal_overrides]` is read by rules (SPEC-rules WO-rules-2). Every setting in force is listed
    in the report's `overrides_in_force` (SPEC-report WO-report-1), and `cctao state` lists the user's config's ones.
- Tests: each refusal is tested in both modes, with its setting unset (refused, the why naming the setting) and set
  (the action goes ahead as documented). The user's config is tested from an absolute home, a home that is not
  absolute, and a config inside the repository being checked.

## WO-cli-3: the agent surface (mission 7)
- Text: the report's text, then a last line naming the next step, by exit code: 0 `next: nothing to do`, or, when
  the report lists any `uncertain` entry, `next: nothing to fix in what was checked; the uncertain entries above
  were not checked clean` (under `--json`, `... the entries in uncertain were not checked clean`), so a run with an
  uncertain entry never reads as passed (ADR 0140);
  1 `next: fix the findings above, or add an approved [[exception]] with its expires date to <rule file>` (Tao
  step 4.3); 2 the fix for the error;
  3 `next: install <engine> (or run without those rules)`, where a rule of the graph engine (Ting, `ting`,
  SPEC-engines) never asks for an install, since cctao does not run Ting yet: its part reads `Ting's checks are not
  available yet`, joined after the other parts with `; `, and alone it is `next: Ting's checks are not available
  yet (run without those rules)` (cli next_step.rs); 4 `next: raise the security findings with their
  owner;
  work goes on`; 5 `next: see the engine output above`, or, when a rule failed on the base (WO-cli-1, `--base`),
  `next: see the engine output above; --added-lines checks the change without running the base`; 6 (SPEC-baseline) `next: fix the paths of each rule that
  covers nothing above, or remove it from <rule file>`, and under `--json` `next: fix the paths of each rule in
  covers_nothing, or remove it from <rule file>`.
- `--json`: the report, plus `exit` and `next`. Nothing else on stdout; diagnostics on stderr.
- **A report that cannot be written** (ADR 0081). The report is written to stdout, text or `--json`, and flushed.
  When a write or the flush fails (a full disk, a closed pipe), at the start or part way, cctao writes
  `cctao: cannot write the report: <error>` to stderr and exits 2, whatever code the report came to. So an empty or
  cut-off stdout never carries the report's code. Bytes already written stay. When stderr cannot be written either,
  the exit is still 2. As at every exit 2, the check appends no savings log line, no session keys (SPEC-savings) and
  no telemetry line (WO-cli-5).
- A refusal names the rule, the place and the fix (from each finding).

## WO-cli-5: the telemetry file (Tao plan step 4.1; CHARTER-tao, what it does 7; mission Must match 8)
- **Its public name.** The README, the reference docs and help text call these files the local findings log: on by
  default, kept on this machine, turned off by `cctao state off` (WO-cli-state). The folder and file names, the
  `telemetry` key in `cctao state --json` and the `telemetry:` line in its text stay as they are.
- **When.** Each `cctao check` that ends in a report (every exit but 2), text or `--json`, appends one line after it has
  printed. Exit 2 (usage, rule-file problems, a base that does not resolve, a report that cannot be written) writes
  none. `cctao rules`, `cctao baseline
  test`, `cctao install` and the other commands write none: `cctao baseline test` runs on folders it makes and removes,
  which are no one's repository. With recording off (WO-cli-state) no check writes one.
- **Where.** `$HOME/.local/state/cctao/telemetry/<root>.jsonl`, the savings log's state folder. `<root>` is the
  id of HEAD's first-parent root: the commit reached from HEAD by following first parents until one has none. So
  every clone and worktree of one repository, and any folder where git answers for it, writes the same file. git is
  asked at the repository top through ccvcslib, as every git question is (Tao plan step 2), with the question
  ccvcslib has had since v0.2.1, `resolve_revision`: cli asks it for `HEAD`, then for `HEAD~N` at N = 1, 2, 4, ... until
  one names no commit, then halves the gap between the last N that resolved and the first that did not, until the
  two are next to each other; the last `HEAD~N` that resolves is the root. That is about 2 log2(D) + 1 questions for
  a first-parent line of D commits (17 for Tao's 222 on develop, 2026-11-27: HEAD, nine powers of two up to
  256, seven halvings). The root is asked only for a run
  that will write a line (HOME set, a report printed).
  Changed 2026-11-27: the first design was the oldest of all parentless commits
  reachable from HEAD, which needs a ccvcslib question no tag has (team ccvcslib had none after v0.2.1 then; v0.5.0,
  the pin then, had none either).
  The two keys differ only in a history with several roots (an unrelated history merged in): there a branch whose
  first-parent line ends in another root writes another file. Next review, for Bob.
- **The line.** One JSON object:
  `{"format":1,"time":"<UTC RFC 3339, seconds>","version":"<what cctao --version prints after the name>","folder":"<the
  rule file's folder, absolute>","head":"<HEAD's commit id>","base":"<the base commit id>"|null,"base_mode":
  "compare"|"added_lines"|null,"kind":"quality"|
  "security"|null,"paths":["<each path argument, under the rule file's folder>"],"exit":<the exit code>,"engines":
  [<the report's engines entries>],"rules":[<report's rules list, SPEC-report WO-report-6>]}`. `paths` is `[]` for the
  whole tree, and `kind` is null without `--kind`, so a partial run is never read as a whole one. `base_mode` is the
  report's (SPEC-report WO-report-3), null without a base. A line with a base and no `base_mode` key was written
  before milestone tao 10, when every `--base` ran the added-lines mode; the format stays 1, since the key is only
  added.
- **How.** As the savings log is written (SPEC-savings, The log; the checks of cli's `home_files/append_under_home`,
  which both files share): the folders are made
  when missing, a symbolic link or anything that is not a folder or a regular file is refused, and the whole line and
  its newline go in one `write_all` on a file opened for append, so each write lands at the end of the file. Lines
  from runs at once are not interleaved unless the system shortens a write, which this spec does not rule out:
  `write_all` then sends the rest as another write, and another run's line can land between the two. A write that
  fails partway can leave a partial line. No HOME, no commit yet (an unborn HEAD), a root git cannot give, or any write failure: no line, nothing
  said, and the output and the exit code are unchanged.
- **A link on Windows is any reparse point** (milestone tao 10, ADR 0018). Wherever cctao refuses a symbolic link
  under the home folder (at a file or a folder on the way to it, for the savings log, the telemetry files, the
  session keys, the install record and the state folder's folders), on Windows it refuses a reparse point of any tag:
  a symbolic link, a junction, a cloud-file placeholder or any other. std cannot tell which tags redirect, so cctao
  trusts none. The check is made at the look, on the metadata's attributes, and again on the opened handle.
  - A refused file or folder is handled as any refused path: the savings log, the telemetry files and the session
    keys are not written, and nothing is said. Install and uninstall fail on a refused install record with its why:
    `<record> is a reparse point, not the install record cctao install writes`; on a refused folder on the way to it,
    as WO-cli-4 says.
  - **Override: `records_through_links`** (ADR 0141, ADR 0144). Default: unset, so the refusal above holds. It is set
    only in the user's config. When set, `cctao check` follows a symbolic link (on Windows a reparse point of any tag)
    at the savings log, a telemetry file or the session keys, or at a folder on the way to one, and writes the file
    the link reaches. What it reaches must still be a regular file, or a folder on the way. On unix the opened handle
    must still be the file looked at, which is now the link's target. A refusal it does not cover still holds: a
    path that is neither a folder nor a regular file. The install record and the state folder's folders are
    `install_record_through_links`'s (WO-cli-4). The refusal says nothing during a check, so its why is shown where
    a person looks: `cctao state` prints `(not read: <why> (override: records_through_links))` beside a file refused
    for a link (WO-cli-state).
  - So in a home folder synced by OneDrive, where files and folders can carry the attribute, cctao records nothing.
    `.local` and `.config` under the profile are outside the folders OneDrive moves by default.
  - **What is left** (ADR 0090). On unix, the handle opened after the look must also be the file looked at, with the
    same device and inode. If it is not, it is refused. Stable std gives no file identity on Windows.
    There the opened handle is refused only when it is a reparse point or not a regular file, so another regular
    file swapped in between the look and the open is read or written as the one looked at. This is the window
    WO-cli-4's "What is left" (ADR 0020) states for the state folder's folders, and it gives nobody anything for the
    same reason: whoever can swap a file under the home folder can also write that file directly. The checks keep out
    a link or a reparse point that a person or a tool made.
- **Never read while working.** `cctao check` never reads the file, and no check output names it (charter: "No agent
  reads it while working"). Only `cctao state`, which a person runs to see what cctao keeps (WO-cli-state), names it
  and counts its lines and bytes. `cctao uninstall` leaves the files, as it leaves the savings log.
- **Limits, stated in the docs.** A shallow clone's first-parent line ends at its boundary, so a shallow clone writes
  a file of its own. Two repositories that share a root commit, such as a fork that kept its history, share one file.
  In a history with several roots, a branch whose first-parent line ends in another root writes another file. The
  root is asked on every run that writes a line, about 2 log2(D) + 1 runs of git for D first-parent commits. Each
  repository's file is bounded and rotated (WO-cli-state, The bound). Where the home folder's variable is unset, no
  line is written, as for the savings log. On
  Windows that variable is USERPROFILE and the file is `%USERPROFILE%\.local\state\cctao\telemetry\<root>.jsonl`
  (SPEC-platforms, The home folder).
- **Tests.** Every test that runs `cctao check`, in process or the built binary, sets the home folder's variable
  (HOME; USERPROFILE on Windows, SPEC-platforms) to a temporary folder it removes, or, in process, gives no home,
  which writes no line; so no test writes the real state folder (the no-HOME form added 2026-11-27). ZUT: the line
  from a given report and run fields; the search, given an answer for each N (depth 0, 1, 2, 3, a power of two, one past it), finds the last N that resolves, and
  gives none when `HEAD` itself does not. ZIT or validation, on a throwaway repository: the root of a history with a
  merge is its first commit; a check in each of two worktrees appends one line each to the one file; a link at the file is refused and nothing is written through it;
  an unborn HEAD writes none; an exit 2 writes none. ZIT, in process (no repository needed: the rule file, the
  engines' outcomes and the root are given): a watch rule's finding is in the line's `rules` entry and in no output,
  text or `--json` (amended 2026-11-27 to the built case, cli-telemetry-watch).

## WO-cli-state: what cctao keeps, its bound and its off switch (milestone tao 10, ADR 0013)
Bob's outside review (2026-12-02): "The local savings/telemetry file: an obvious off switch, a size bound with rotation, and
'cctao state' showing where it lives and what it holds."
- **What cctao keeps,** all in the state folder `~/.local/state/cctao` (`%USERPROFILE%\.local\state\cctao` on Windows,
  SPEC-platforms):
  - `savings.jsonl`, the savings log (SPEC-savings, The log);
  - `telemetry/<root>.jsonl`, one per repository (WO-cli-5);
  - `sessions/<session>.keys`, the run keys of each session (SPEC-savings, Once per session);
  - `installed`, the install record, written by `cctao install` and `cctao uninstall` alone (WO-cli-4);
  - `imports.jsonl`, the record of `cctao import ruff`, written whatever `state` says (SPEC-engine-settings).
  `cctao check` writes the first three. They are what "recording" means below.
- **The off switch:** `state = false` in the selected user file (Home config). The default is true.
  - `cctao state off` writes `state = false`, and `cctao state on` writes `state = true`. Both update the selected
    file, even when it is the legacy file. Only when neither exists do they create the canonical file and any
    missing folder. They keep every other key and comment as written. A `state` that is not a bool is replaced,
    and unknown keys are kept. A file that does not parse, or whose `state` is a table or a dotted key, is left as it
    is: exit 2, with the why and the fix "fix or remove <file>". A config that is a link, or not a regular file, or a
    folder on the way to it that is a link, is refused as every file cctao writes under the home folder is (WO-cli-5):
    exit 2, naming the entry refused. The file is written whole through a temporary file beside it. With no home
    folder: exit 2, `<HOME|USERPROFILE> is not set`.
  - **Override: `config_through_link`** (ADR 0141, ADR 0144). Default: unset, so the refusal holds, and its why ends
    `(override: config_through_link)` when the entry refused is a link. It is set only in the user's config, the
    file it guards. When set, `cctao state off|on` follows a link at the config or at a folder on the way to it, and
    writes the file the link reaches, whole, through a temporary file beside that file, so the link stays. What it
    reaches must still be a regular file, or a folder on the way. A dotfile manager's linked config can then be
    switched with the command.
  - Reading the config follows a link: `cctao check` and `cctao state` read a linked config, as a dotfile manager
    leaves it. Permission to write through the link for `state off|on` does not extend to `config relocate`.
  - Each prints one line, `recording off: cctao check writes nothing under <state folder>`, or `recording on`.
  - With recording off, `cctao check` writes nothing in the state folder and reads nothing from it: no savings log
    line, no telemetry line, no session keys. With no keys a run cannot be counted once per session, so nothing is
    counted, as with no session (SPEC-savings): no savings line, and `saved` in `--json` has every `chars` 0;
    `output_chars` is still this output's. The findings, the output and the exit code are the same either way. The
    install record is not recording; install and uninstall still keep it.
  - The config is read on every `cctao check` that would record (a home folder set, a report printed), not only
    when K ≥ 1. A bad file gives SPEC-savings' one stderr line on each such check and the defaults, so recording
    stays on.
- **The bound:** each log file, `savings.jsonl` and each `telemetry/<root>.jsonl`, holds at most 16 MiB.
  - A line that would take a file past 16 MiB is written after the file is renamed to `<name>.1`, replacing any
    `<name>.1` already there; the line then starts a new file. One older file is kept, so each log takes at most
    32 MiB. The rename is refused, as a write is, when `<name>.1` is a link or not a regular file: then nothing is
    written. A rename that fails writes nothing either. Under `records_through_links` a log reached through a link
    is rotated where it is: the file the link reaches is renamed to `<target>.1` beside it. A `<target>.1` that is a
    link is still refused (Kong #18310).
  - A session's keys file is started anew when a write would take it past 16 MiB: its old keys are dropped, so those
    runs count again. That errs toward counting again, as SPEC-savings' store does.
  - When `cctao check` writes a keys file, it removes each other keys file in `sessions/` that has not changed in 30
    days. A session idle that long counts its runs again.
  - Two runs at once can each rotate the same file. Then one older file can be lost; that is a stated limit.
- **`cctao state [--json]`:** where cctao keeps things and what they hold. It reads file sizes, line counts, and from
  each log's last line its `time` and `folder`. It prints no other part of any line: findings stay in the file.
  - Text, in this order:
    - `state folder: <path>`;
    - `recording: on|off (turn off: cctao state off)` or `(turn on: cctao state on)`;
    - `config: <path>` names the selected path as found, as does `config.path` in JSON. When neither file exists,
      show the canonical path with `(missing: defaults)` in text;
    - `overrides: <setting>, ...` naming the user's config's settings in force in name order, or `overrides: none`
      with none (ADR 0144). `cctao state` checks no repository, so the config it reads is always trusted: with no
      home folder it shows no config, and with one that is not absolute it stops first (SPEC-platforms). So it has
      no not-applied form (ADR 0147);
    - then one line per kind of file:
      - `savings log: <path>, <lines> lines, <size>[, older <size>], last <time>`, then `  each line: time,
        folder, verb, output and baseline tokens, session`;
      - `telemetry: <folder>, <n> repositories, <size> in all`, then one line per file, `  <root id>  <lines>
        lines, <size>, last <time>  <the folder of its last line>`, then `  each line: time, version, folder, head,
        base, base mode, kind, paths, exit, engines, and each rule's state with its findings' path, line and
        message`;
      - `session keys: <folder>, <n> files, <size> in all, oldest <date>`, then `  each line: a rule, its engine,
        and hashes of the files its run read`;
      - `install record: <path>` with `(none)` when missing;
      - `import record: <path>, <lines> lines, <size>, last <time>`, then `  each line: time, folder, the rule
        file, the ruff settings file renamed or cut, the cut tables' bytes and offsets, each written file's hash; or
        the import a restore closed`. The import record is never rotated, since a restore needs every open import,
        so it shows no older file. It lies beside the install record, so its line looks at the state folder's
        folders as the install record's line does: it follows their links only under `install_record_through_links`
        (WO-cli-4), and when that setting is unset, a folder refused for a link has a why ending
        `(override: install_record_through_links)`. A link at `imports.jsonl` itself is refused whether or not the
        setting is set, and its why has no ending, since no setting lifts it;
    - last, `bound: each log 16 MiB, one older file kept; keys files unchanged for 30 days removed`.
  - Sizes: bytes below 1024 (`512 B`), whole KB below 1 MiB (`312 KB`), then MiB to one place (`16.0 MiB`). Right
    after the path, a file or folder not there says `(none)`, and one refused (a link, or not a regular file) says
    `(not read: <why>)` in place of its size. The `each line:` lines always print.
  - `--json`: one object with the same facts, `{"state_folder", "recording", "config", "overrides", "savings",
    "telemetry", "sessions", "installed", "imports", "bound"}`. `overrides` is `{"in_force": ["<setting>", ...]}`
    (ADR 0147). Each file is `{"path", "bytes", "lines", "last"}`; a log
    adds `older_bytes`, the size of its `<name>.1`, which for `imports` is always null.
  - No home folder: `state folder: none (no <HOME|USERPROFILE> set): cctao keeps nothing`, exit 0; in JSON
    `recording` is false, `bound` is given as always, and every other key is null, `overrides` included
    (Kong #18310).
  - Exit 0; 2 for a usage error. `cctao state` writes nothing and asks git nothing.
- **Help and docs:** `cctao help` names `cctao state`, `cctao state off` and the bound. README and OUTPUT.md say where
  the files are, what a line holds, the bound and the switch; the Backporter keeps README's wording.
- Tests (rule 11): ZUT, given sizes and lines: the text and JSON of `cctao state`; no home folder. ZIT on a temporary
  home folder:
  - `cctao state off`, then a check writes nothing in the state folder, and the findings and exit are the same;
  - `cctao state on` keeps a config's other keys and comments, and a config that does not parse is exit 2,
    untouched;
  - a config that is a link: `cctao state off` is exit 2 and the file it points to is unchanged, while `cctao check`
    reads it;
  - with a small bound given through the seam, a log past it rotates to `.1` and a second rotation replaces it;
  - a `.1` that is a link is refused;
  - a keys file past the bound starts anew, and one unchanged for 30 days (its time set by the test) is removed.

## Tests (rule 11)
- ZUT: argument parsing, exit-code choice from a given report, next-step line.
- Validation, `--base` (milestone tao 10), the built `cctao` with real ruff on a throwaway repository: the base
  defines `def helper():` and calls `helper()` lower down. The change renames the definition only. `cctao check --base`
  reports ruff `F821` (undefined name) at the unchanged call line, and `--added-lines` does not. A finding that the
  base already had, moved down by an insertion, is reported by neither. A rule that fails on the base gives exit 5 and
  the `--added-lines` next line. `--added-lines` without `--base` is exit 2.
- ZIT, approvals and `who` (milestone tao 10), on throwaway repositories with real commits and set authors:
  - an exception committed by its approver is verified, and one committed by another author is not, with the why;
  - one only in the working tree is `not committed`;
  - one brought by a merged side branch is found at its own commit;
  - the base's `[approvals]` governs when the change removes it, and `approvals_weakened` is listed;
  - (ADR 0023) an exception the base holds whose approver another author's commit swapped is not verified, and
    one the new approver swapped in their own commit is; `--loosened` lists neither;
  - (ADR 0023) a change that adds the rule file with `[approvals]` (no rule file at the base) checks every
    exception under `check --base`, and `--loosened` refuses that base with exit 2;
  - (ADR 0023) a rule whose `config` names a file above the repository's top is exit 2 under `--loosened`, naming
    the rule and the file, with the fix;
  - each loosening's `who` names the commit that made it;
  - an ast-grep YAML edited in place is `check_file_changed`.
  - Signatures: a commit signed with a throwaway SSH key and an allowed-signers file the test writes is verified,
    and an unsigned one is `no good signature`.
- ZUT and ZIT by what a test runs (SPEC-layers, tests per kind):
  - cli's worlds are cli's own code, so a test that drives cli through a world with stand-ins is a ZIT (rule 11).
  - So is one that runs the real world (git, the disk, processes, the clock).
  - A ZUT tests a function whose path reaches no world and does no I/O.
- **cli's library is the program's own** (ADR 0084):
  - cli is the `program` kind, and no crate depends on it (SPEC-layers). So the items `lib.rs` exports serve only
    `main.rs` and cli's own `tests/` suites, and promise nothing to another zone.
  - The worlds `CheckWorld`, `BaselineWorld` and `RulesWorld`, with their `real(...)` constructors, are the seam
    that `tests/world` and `tests/validation` drive. They are a test seam, not public surface: their signatures
    change with cli's code, and the change needs no ADR.
  - What cli promises is the behaviour of `cctao` that this spec states: its commands, output, exit codes and
    files.
- The layer check (SPEC-layers): the ZUT `layer_judge` and the RIT `layer_dependencies`.
- Validation: a test that runs the built `cctao`, with stubbed engines or real ones (rule 11).
- **Validation, performance** (milestone tao 5; Orc-Tao sets the measures, #18457). Two runs of `cctao check`:
  - on Tao's own repository at the tag `v1.2.0`, cloned from the local checkout (never the network) into a
    throwaway folder the test removes. The clone is a repository the test made, so this meets the product rule that
    nothing runs against a real team's repository (Orc-Tao #18459). The live checkout is only read, by `git clone`.
    The run sets a temporary HOME, so nothing is written to the user's state folder. It is offline:
    `CARGO_NET_OFFLINE=true`, with `CARGO_HOME` kept at the user's cargo home so clippy finds the locked
    dependencies there. A dependency that is not already there fails the run; it is never fetched;
  - on a fixture the test generates: 1,000 files in Rust, Python and Swift, with ast-grep, ruff and SwiftLint rules
    and a house rule, checked with `--base` against a 100-file change.
  - Each run records two measures: the wall time, and Tao's own time. Tao's own time is the wall time minus the union
    of the engine processes' intervals, which PATH wrappers the test writes record. The product is not changed for
    this. git is not wrapped: git that cctao runs for its own work (the base copy, the repository reads) counts as
    Tao's own time, since that is the time tao 5 cuts (Orc-Tao #18538).
  - Each wrapper takes time to start before it can read the clock. That start-up is the cost of the measuring
    harness, not Tao's own time and not the engine's, so the run takes it out. It times a control wrapper, the same
    script around `/usr/bin/true`, 11 times per fixture in the same run, and takes the median start-up per call.
    Tao's own time is then the wall time, minus the union of the engine intervals, minus the number of wrapped calls
    times that median. The record prints, beside the measures, the median start-up, the lowest and the highest of
    the 11 control start-ups, and the call count, so a reading can be checked and a noisy start-up seen. Without
    the correction the measure would be biased against the binary that starts more engine runs (cli #18658,
    Orc-Tao #18662, #18823).
  - Both binaries are release builds (`cargo build --release`), so the baseline and develop are compared like for
    like.
  - Every engine a measured run's rules use must be on PATH: ast-grep, ruff and SwiftLint for the fixture, and
    each engine Tao's own rule file names for the clone. If one is missing, the run fails before it times
    anything, as "cannot measure", and names the engine. It never leaves the engine out of the record, since a run
    without it times cctao's not-available path, not a check like the baseline's (cli #18649).
  - Each measure is the median of 5 runs after a warm-up, on macOS only, since the measure is not OS-specific (rule
    18). The baseline is the installed `v1.2.0` binary, built from the tag's commit 5d935170.
  - The run records its measures and fails on no threshold until Bob sets the target (milestone tao 5). A measure
    lives in validation, never in a unit or zone test (rule 11).
- Acceptance (Done 1-10, `make accept`) is validation: the orchestrator sets its measures and thresholds, and the
  lane that owns the code writes the tests (rule 11). Real engines,
  throwaway repos, no codeteam variable set.

## WO-cli-4: install and uninstall (one contract for ts, mr, cctao)
As built since develop 950c9cd (Tao step 5 part 1, SPEC-rename): one name, no link.
- `cctao install [--no-place] [--target claude,codex,cursor] [--mode skill] [--location local] [-y]`
  - Placement: the real file is `cctao` in the user's XDG bin folder (`$HOME/.local/bin`), no root. Install and
    uninstall read the selected home config without moving it. State stays in `$HOME/.local/state/cctao`
    (it holds what install writes, the savings log, the
    telemetry files of WO-cli-5 and each session's run keys, `sessions/<session>.keys`, SPEC-savings). On Windows the
    file is `cctao.exe` and `$HOME` is `%USERPROFILE%` (SPEC-platforms). Running from a package-manager prefix
    (`/opt/homebrew`, `/usr/local`; none on Windows) skips placement; `--no-place` forces that. Anything at the
    binary path or a skill path that the install record does not name is kept, with a line `kept <path>: it was not placed by cctao install; ...`, and the run still exits 0.
  - No second name: install makes no link. `--short-name`, the clash check for a `tm` on PATH (`tm_owner.rs`) and the
    record's link entries are deleted; `--short-name` given is an unknown flag (exit 2).
  - Harness wiring, offered, never required: `--target` from the detected harnesses, interactive picker by default.
    `--mode skill` only (no MCP for Tao): writes the Claude Code user skill `skills/cctao/SKILL.md`, or the project's
    `.claude/skills` with `--location local`. The skill text is compiled into the binary; it says cctao does not
    run Ting yet, so a ting rule always reports not available. `-y`: everything detected,
    no prompts.
  - **The picker** (ADR 0081). It writes its prompt to stderr and reads one answer line from stdin. When the prompt
    cannot be written or flushed, install writes WO-cli-2's line `cctao: cannot write the report: <error>` and exits 2
    before any disk step, so nothing is placed. An answer that cannot be read wires no harness, as Enter does.
  - **The harnesses offered** (ADR 0039; accepted 2026-12-11, built after the stop lifts): `claude`, `codex` and
    `grok`, in that order, so the usage line reads `[--target claude,codex,grok]`. Each is detected when its folder
    (`.claude`, `.codex`, `.grok`) is a folder in the home folder, and its skill is
    `<home or project top>/<folder>/skills/cctao/SKILL.md`.
    - **grok** is Grok Build, the CLI (`grok`) and the desktop app (`/Applications/Grok Build.app`) alike: both run
      the same agent host from `~/.grok` and read its skills (`~/.grok/skills/`, user; `.grok/skills/` at the
      project top, local). One target wires both. cctao has no MCP server, so it runs no `grok mcp` command and
      writes nothing else under `~/.grok`. Grok also loads `~/.claude/skills/`, so with both targets Grok sees the
      cctao skill twice under one name, with the same text; that is harmless, and install says nothing of it.
    - **cursor is no longer offered:** install never writes `.cursor`. `--target cursor` is a usage error (exit 2),
      `cursor is no longer offered`, with the fix naming the three. A cursor skill an earlier install wrote stays in
      the record, and `cctao uninstall` removes it as it removes every recorded file.
- `cctao uninstall`: first restores every import `imports.jsonl` holds (SPEC-engine-settings, Restore, and
  uninstall); then removes exactly what its own record names (the binary and the skill files) and nothing else; it
  never touches `~/.local/bin/tm`, `~/.local/bin/temperare`, `skills/temperare/` or `~/.local/state/temperare/`.
  - Under `install_record_through_links`, uninstall reads `imports.jsonl` in the state folder its links reach, and
    appends each restore's line there, as it keeps the install record there (Kong #18310).
  - **Order, and the `next:` line of a failure** (milestone tao 10, ADR 0016): the
    recorded files first, then the folders install made that do not hold the record (each only once it is empty,
    deepest first), then the record, then the folders that hold it. The running binary, when the record names it, is
    the last file removed, so a failure on any other file leaves it in place and the `next:` line `Fix the cause
    above and run cctao uninstall again.` holds. A failure removing it keeps that line; on Windows it is SPEC-platforms'
    line to run uninstall from a copy outside the bin folder.
  - Once it is gone (removed, or on Windows moved to the temporary folder), what a failure leaves is folders and
    perhaps the record, which need no cctao to remove. A failure before the record is removed says `Fix the cause
    above, then remove <record> by hand, and each of these folders only if it is empty: <folders>.`, naming every
    recorded folder still there, in the order uninstall removes them; with none left it ends at `by hand.`. A
    failure after the record is removed says `The record is removed; remove each of these folders by hand only if it
    is empty: <folders>.`. Neither sends the user to a `cctao uninstall` that is no longer there.
- **The state folder's folders are looked at first,** on every platform. Before install places anything and before
  either command reads the record, each looks at `.local`, `.local/state` and `.local/state/cctao` under the home
  folder, outermost first, as WO-cli-5 looks at a folder on the way to a file cctao writes there.
  - A folder that is a symbolic link, on Windows a reparse point of any tag, or anything else that is not a folder is
    refused: exit 1, with the why `<folder> <what>, not a folder cctao keeps its install record under`. `<what>` is
    the first that holds of `is a reparse point` (Windows), `is a symbolic link` and `is not a folder`. The `next:`
    line is install's `Fix the cause above and run cctao install again; nothing was placed.` or uninstall's `Fix the
    cause above and run cctao uninstall again.`.
  - **Override: `install_record_through_links`** (ADR 0141, ADR 0144). Default: unset, so the refusal holds, and a
    why for a link or reparse point ends `(override: install_record_through_links)`. It is set only in the user's
    config. When set, install and uninstall follow a symbolic link (on Windows a reparse point of any tag) at
    `.local`, `.local/state` or `.local/state/cctao`, and at the install record (WO-cli-5). They keep the record in the
    folder the links reach. Each look, and each look again at use (below), takes the identity of the folder or file
    reached, so a link changed between two looks is still caught. Anything that is not a folder, or not a regular
    file at the record, is still refused.
  - A folder not there is not refused: install makes it, and uninstall, finding no record, says there is nothing to
    remove and exits 0. A refused folder fails uninstall even when no record lies behind it, since cctao does not look
    through it to find out.
  - Only these three: the bin folder and the skill folders are not looked at this way.
  - **And again at each use** (milestone tao 10, ADR 0020). On unix each look keeps the folder's identity, its device
    and inode, taken when the walk finds the folder or when install makes it. Install looks again after it reads the
    record, right after `make_dirs` (where it takes the identity of each folder it made), and before it writes the
    record. Uninstall looks again after it reads the record and before it removes the record and the folders that
    hold it.
    - A folder now refused as above gets that why. Two cases get `<folder> changed while cctao was using it, not a
      folder cctao keeps its install record under`: a folder there at one look and gone at the next, on every
      platform, and on unix a folder that is still a folder but not the one looked at.
    - Either is exit 1, with the `next:` line that point already has. Before anything is placed or removed, that is
      the line above. At install's record write, it is the line naming what the record does not hold. At uninstall's
      removal of the record, it is the line the order above gives: `Fix the cause above and run cctao uninstall
      again.` while the running binary is still in place, and the line naming what to remove by hand once it is gone.
  - **What is left** (ADR 0020). std opens a file by its path, so a folder swapped and swapped back between two looks
    is not caught. Closing that needs opens relative to an opened folder, which std does not give. On Windows,
    stable std gives no folder identity, so a later look catches only a reparse point, a non-folder or a folder gone.
    Whoever can swap one of these folders can also put a record of their own in it, with no link at all. So the
    window gives nobody anything they could not already do. The looks keep out a link that a person or a tool made.
    The state folder serves one user, running one install or uninstall at a time (ADR 0140): two run at once on the
    same folder can leave installed files that the record does not name. Each still stops with exit 1 on a change it
    detects. README and the help say so.
- `cctao --version` prints `cctao <version> (<commit>)`.
- Tests: install and uninstall into a temporary home folder, on every platform; a file at the binary path that
  install did not place is kept; a link at `.local/state` (on Windows a junction) fails install and uninstall with
  exit 1, with and without a record behind it, and nothing is written or removed through it; a state folder replaced
  after the walk by a link, or on unix by another folder, is refused at the next look with its why; harness
  detection on fake config folders; placement skipped under a fake package-manager prefix; on Windows, uninstall run
  by the placed `cctao.exe` leaves nothing at its path (SPEC-platforms, Tests).
- The cli starts no program itself (procio starts programs; ccvcslib starts git for the git questions).
- **How cli writes a whole file** (ADR 0079). There are two ways, both through `Files` (SPEC-layers, What ports
  promises):
  - a file it puts at a path, whether placed, recorded or rewritten, is written to a temporary file beside it
    (`write_new_file` with the mode the file ends with, owner-only while written) and renamed over the path;
  - a file it makes new, such as import's `tao-ruff.toml` and the `.old` backup, is `write_new_file` with no mode.

  A rewritten file keeps its mode, read with `read_info`. A file cli read through a looked open, checked against
  the look (`cctao state`'s config), keeps instead the mode of the handle that open returned: the file the look
  checked, permission bits only, on unix, and no mode elsewhere (ADR 0118). That the handle is read, not the path,
  owes no test row and is checked in review: the two give different modes only when the file at the path is
  replaced between the open and the read. A test could arrange that only through a seam the product does not use
  (house design rule 8; ADR 0123). The rename replaces a file or a link to a file at the path,
  and never writes through it. A folder, or a link to a folder, at the path refuses the write, naming the path, and
  the temporary file is removed. cli's link looks at the home folder's folders (WO-cli-5's state-folder look and
  its rechecks), and its reads under that folder (the install record's included), stay on std. There WO-cli-5
  counts a reparse point of any tag as a link, and `FileKind::Link` is only std's `is_symlink` (SPEC-platforms,
  Other differences 4 and 5). Install's `make_dirs` is not one of them: it asks only whether each missing state
  folder is there and makes it, so it goes through `Files` (`read_info`, then `make_dir`). The std recheck right
  after it is the link look.
- **The why of a failed `Files` call** (Coord-cli #18218). Where a cli message gives the `<why>` of a failed `Files`
  call, it is the `FileError`'s, in cli's words: `is not there`, `is not text`, `is not a file`, `is not a folder`,
  `is a symbolic link`, `is outside the folder`, `already exists`, `changed while read`, `is hard linked`, or
  `cannot read <folder>`. Any other error, a permission error among them, keeps the system's own text. This holds for
  import's reads of the rule file, `pyproject.toml` and ruff's settings files, as for every other `Files` read.
- Windows (Tao step 3, milestone tao 10; ADR 0010): install and uninstall work on Windows, as SPEC-platforms
  "Install and uninstall on Windows" says. In short:
  - the file is `cctao.exe` in `%USERPROFILE%\.local\bin`, with no file mode;
  - the PATH note matches entries as Windows compares folder names;
  - install edits neither PATH nor the registry;
  - uninstall run by the placed `cctao.exe` moves that running file into the temporary folder when Windows will not
    delete it.

  Their tests are written to run on Windows, and `make check-cross` compiles them for it; no Windows run is made
  (SPEC-platforms). A gate left is listed with its reason (SPEC-platforms, Gates).
