# SPEC engine settings: a project's own engine settings and Tao's rules (2026-12-10)

Governed by: Bob, 2026-12-10, through creator #6889 (ADR 0034): "Tao merges its ruff rules with the project's own
ruff settings (select, ignore, per-file-ignores and the rest). (1) By default the project's settings win where the two
disagree; a Tao preference flips that so Tao's rules win. (2) A command imports the project's ruff settings into Tao's
rules and renames the project's ruff file to <name>.old (ruff.toml or .ruff.toml; when the settings live in
pyproject.toml, do not rename pyproject.toml: move its [tool.ruff] tables out into a .old file and leave the rest of
pyproject.toml alone). (3) Uninstall restores the project's ruff settings exactly as they were. Same pattern for the
other engines' own config files where it applies." And product.md: "The rule file is the only home for a rule and for
an exception; every report counts the exceptions in force."

ruff first. Each other engine whose own config file selects or silences checks (SwiftLint's `.swiftlint.yml`, pylint's
`.pylintrc`, ESLint's config, and the like) takes the same three parts in an engines order of its own, with its lines
added here before it is built. ENGINES.md says which engines have them.

Lanes: rules (the preference key, ruff's params), engines (the merged run, the settings-silenced findings), report
(counting them), cli (the import command, restore, uninstall).

## The project's ruff settings
- They are one file per rule file, found by a search: the first folder, from the rule file's folder up to the
  repository's top and no higher, that holds `.ruff.toml`, `ruff.toml` or a `pyproject.toml` with a `[tool.ruff]`
  table, in that order. ruff's own search would go on above the top and to ruff's user settings; cctao stops at the
  top, so a check depends on the repository, not on the machine it runs on. The folder cctao is started in plays
  no part: a check started in a subfolder searches from the rule file's folder to the top, as one started at the top.
- **A rule's settings file** is the file its `config` names, else the project's settings. The merge is made per
  rule, with that rule's settings file: ruff rules whose settings files differ run apart, one run per file. `P`
  and `ruff-project` come only from the project's settings, in the run of the rules that use them (with no such
  rule, in a run of their own); a code in `P` is reported once. A run on another settings file (a rule's `config`)
  gets no `P`: it selects only its own rules' codes, the selectors in that file add no finding, and no
  `ruff-project` finding comes from it.
- **Silencers** are the settings that turn a code off: `ignore`, `extend-ignore`, `per-file-ignores`,
  `extend-per-file-ignores`, at the top level or under `lint`. **Selectors** turn a code on: `select`,
  `extend-select`, under either. Every other setting (line length, target version, a plugin's options, `exclude`,
  `extend-exclude`) is neither: it always applies, from whichever side sets it, and a file the project excludes is
  not checked.

## 1. The merge
- Tao's ruff rules gain two params (SPEC-engines, params into ruff): `ignore = ["<selector>", ...]` and
  `per_file_ignores = { "<glob>" = ["<selector>", ...] }`, Tao's own silencers. Any other param stays Failed. A
  `per_file_ignores` glob with a `/` in it is relative to the rule file's folder, as import writes it (section 2,
  Paths); one without a `/`, `*` included, matches at any depth under the checked paths, as in ruff. One that
  starts with `/` is an absolute path, as ruff reads it, and names the same files from any folder (ADR 0086).
  - **Tao's silencers are one side**, as the project's are (The merge, How). Every ruff rule's `ignore` and
    `per_file_ignores` go into every ruff run, whichever rule carries them. A rule's `paths` or `kits` do not limit
    them, so a code a rule ignores is silenced for every ruff rule in every file. To silence a code for some files
    only, write a `per_file_ignores` glob for those files.
  - When the rule file is read (SPEC-rules, WO-rules-2): a selector or glob beginning with `-` is a Problem, as for
    `check`. A `per_file_ignores` glob is ruff's, so cctao does not compile it; ruff judges it. Each must be a string
    (a list of strings for the selectors), on a rule or an `[[override]]` alike; otherwise it is a Problem.
  - On a rule of another engine, the two params are that engine's to refuse: Failed at run time, as any param it
    does not take.
  - Adding either, or an entry to either, is listed by `cctao rules --loosened` as `params_changed` (SPEC-baseline,
    What a change loosened), as any other params difference is.
- **What the merge adds to `--loosened`:** a change of `settings_win` is listed as `settings_win_changed`, `before`
  and `after` holding the values. A project ruff settings file (The project's ruff settings, above) whose bytes
  differ between the base and now is listed as `config_file_changed` for each ruff rule, `after` holding its path,
  since a silencer added there makes a rule report less.
  - engines writes them into ruff's `--config` values as TOML strings, quoted and escaped, so no value can add a
    setting of its own.
- **The preference:** top-level `settings_win = "project"` or `"tao"` in the rule file, default `"project"`
  (SPEC-rules, WO-rules-1). It is the rule file's, so every user of the repository gets the same answer.
- Each `cctao check` runs ruff with both sides merged (How, below). What it reports, with `T` the codes Tao's ruff
  rules select and `P` the codes the project's selectors select. `P` holds only what the project's `select` and
  `extend-select` name: with neither, `P` is empty, and ruff's default set gives no `ruff-project` finding.
  - **`settings_win = "project"`:** a finding of a code in `T` or `P` is reported unless a silencer of either side
    turns that code off for that file.
  - **`settings_win = "tao"`:** for a code in `T`, only Tao's silencers apply; the project's are not used. For a code
    in `P` and not in `T`, both sides' silencers apply.
  - The same `[[exception]]` matching then applies to every reported finding, as today.
- A finding of a code in `P` that no Tao rule selects is reported under the rule `ruff-project`: kind quality,
  severity warning, owner as `owner_for` gives, fix `Follow ruff's advice for <code>, or turn it off in tao.toml.`.
  `cctao rules` lists it, marked `(from the project's ruff settings)`, when the project has selectors. It is not
  listed when the project's ruff settings cannot be read. That covers three cases:
  - the rule file's folder does not resolve;
  - a settings file, or a file it `extend`s, is not there, cannot be read or does not parse;
  - the chain extends itself.

  The other rules are listed as always, and the exit code does not change. `cctao rules` says why on stderr in one
  line, in the form of the other warnings: `cctao: warning: ruff project settings not read: <why>`. The why is the
  one a check gives when its count fails on the same settings; for a folder that does not resolve, it names the
  folder. That case also shows in the listing, since every rule's engine there is NotAvailable naming the folder
  (SPEC-engines, `availability_in`). Under
  `--json` every rule object carries `"from_project_settings"`, `true` on `ruff-project` and `false` on the rest. An
  `[[exception]]` may name it.
- **What the settings silenced is counted.** A finding the run would have reported with every silencer emptied, and
  that a silencer took out, is silenced. The report's JSON lists each silencer entry that took out at least one
  finding in `settings_silenced`, as `{"source": "project" | "tao", "file": "<settings file>", "setting": "<key>",
  "entry": "<glob or selector>", "rule": "<id>", "silenced": n}`; an entry that took out none is neither listed nor
  counted. Each listed entry counts once in `exceptions_in_force`, and its `n` in `counts.silenced`, in that rule's
  `silenced_by_rule`, and in the telemetry record's per-rule `silenced`, so the per-rule counts add up to the total.
  A watch rule's entries are treated as its `[[exception]]`s are (SPEC-report, WO-report-5): listed and counted in
  `exceptions_in_force`, their `n` only in the telemetry record. engines and cli hand report every entry; report
  applies the watch split. Handing the list in again replaces it. So `0 silenced, 0 exceptions in force` holds only
  when nothing was turned off.
  - **A count that cannot be made** (under either `settings_win`: the rule file's folder does not resolve, a
    settings file does not read, a stripped copy cannot be made, the silenced run or a glob run stops, or its
    output cannot be read): every ruff rule whose check run completed in that check, `ruff-project` included (the
    silenced run selects `T` and `P`), is Failed with the why, and none
    of their findings is reported. The engine is there but the run could not be made as asked, and a report
    without the count would say `0 silenced` when nothing was counted. The count is made once per check, so one
    failure fails every ruff rule it covers.
- **How** (proven on ruff 0.17.4; the record is ENGINES.md, where the engines lead writes each run's arguments: a
  `--config` override merges with the project's `ignore`,
  `extend-ignore` and `extend-per-file-ignores` rather than emptying them, so overrides cannot empty silencers).
  ruff resolves selectors, silencers and globs in every run; cctao applies none of ruff's.
  - **The settings file passed:** every run passes its rules' settings file with `--config <path>` and runs with its
    working folder at the folder of that file, where ruff resolves the relative paths of a
    `--config` file. With `--config`, ruff reads that file, and every file it `extend`s, for every checked file, so
    any other ruff settings file deeper under the rule file's folder is not read. `cctao check` says so on stderr in
    one line per check, of the
    same form as the newer-engine warning: `cctao: warning: ruff settings not read: <path>, <path> (ruff reads only
    <settings file> under --config)`, with each settings file the check's completed ruff runs passed, joined by `, `.
    When the completed runs passed none (no project settings, ruff run with `--isolated`), the brackets say `(ruff
    runs with --isolated)`. When no ruff run completed in the check (not available, refused, no file), ruff read
    nothing and no line is printed. Every path is relative to the repository's top. The line never changes the exit
    code. It names
    every deeper `.ruff.toml` and `ruff.toml` that is a regular file (or a link to one), readable or not, and every
    deeper such `pyproject.toml` that holds a `[tool.ruff]` table, cannot be read, or does not parse as TOML (cctao
    cannot tell whether it holds one). A file that a run's settings file `extend`s, at any depth, is read and is not
    named. A folder or a dangling link at a settings name is not named: ruff skips it. A deeper settings name whose
    look fails for a reason other than nothing being there, such as permission denied, is named: cctao cannot tell
    whether ruff would read it (ADR 0111). The line only warns, so that look fails no rule.
  - **The extend chain** (ADR 0091): cctao follows it as ruff 0.17 does, so it reads the files ruff reads.
    - The settings file passed is already absolute, so cctao makes nothing absolute against a working folder. Before
      any run, cctao resolves the rule file's folder through the file system to its absolute real folder. A rule's
      `config` is joined to that folder, and a project settings file is found under it. ruff makes a relative
      `--config` absolute against its working folder; an absolute one it takes as written. On Windows, resolving
      gives the verbatim form `\\?\X:\...`. `--config` gets the plain `X:\...` form, made by program-path's
      `strip_verbatim_disk`, as the paths a run targets are (ADR 0092).
    - Each `extend` is joined to the folder of the file that names it.
    - Every path is folded by its names alone: a `.` is dropped, and a `..` removes the name before it. No link is
      resolved, so `link/../x` is the `x` beside `link`, wherever the link leads.
    - The folded path is the file read. It is also the path compared: a file the chain has already reached is a cycle,
      and cctao gives `the ruff settings <file> extend themselves`. ruff fails on the same chain with `Circular
      configuration detected`.
    - A key cctao reads from a file of the chain whose value is not of the type ruff takes (a string where ruff takes
      a list, as in `select = "E"`) makes that file one that does not parse (ADR 0103), with the why naming the file and the
      key. ruff 0.17.8 refuses such a file too (`invalid type: string "E", expected a sequence`, exit 2). Dropping
      the key instead would merge and count settings that ruff never runs.
  - **Tao's globs in the run:** each glob of a rule's `per_file_ignores` with a `/` in it, but not at its start, is
    rewritten from the rule file's folder to the folder of the settings file the run passes, wherever that folder
    sits: above the rule file, as a `ruff.toml` at the repository's top is, and for a settings file that `extend`s
    another. A glob without a `/`, `*` included, is passed as written: ruff matches it at any depth, and a prefix
    would narrow it. A glob that starts with `/` is passed as written too: it is absolute, so no folder changes
    what it names (ADR 0086).
    **Across drives** (ADR 0085): when the rule file's folder and the settings file's folder have different Windows
    path prefixes, no relative glob can name the file. That means different drive letters, different UNC servers or
    shares (`\\server\share`), or a drive letter against a UNC share, as when a rule's `config` names a file
    elsewhere. So a glob that has to be rewritten (a `/` in it, but not at its start) cannot be. Then each rule of
    that run is Failed, with the why `cannot rewrite per_file_ignores glob "<glob>" from <rule file's folder> to
    <settings file's folder>: they are on different drives or shares`, and the run is not made. As with a count
    that cannot be made, a run without Tao's silencer would report findings the rule file turned off. A rule whose
    globs are all passed as written (no `/`, or a `/` at the start) is not affected.
  - **The project's globs in the run:** passed as written. Under `--config`, ruff reads the per-file globs of the
    passed file, and of every file it `extend`s, from the run's working folder.
  - **The merged run:** the run's settings file as it is, with Tao's checks added by `--extend-select` when that
    file has selectors and by `--select` when it has none. The silencers go in one quoted TOML `--config` override
    of `lint.extend-per-file-ignores`: every ignore-type silencer (the project's `ignore` and `extend-ignore`, then
    Tao's `ignore`) as one entry for the glob `*`, then Tao's `per_file_ignores` entries. ruff 0.17 turns back on a
    code an `ignore` turned off when a selection names it, and a per-file entry holds under any selection. The
    project's own per-file entries stay in its file. What is reported is as above.
  - **The stripped copy:** a temporary copy of the run's settings file with every silencer key removed, in cctao's
    temporary folder and removed after the run. A `pyproject.toml` gives its `[tool.ruff]` tables, copied out the
    same way. A file the settings `extend` is copied and stripped too, and the copy's `extend` names that copy.
    Only silencer keys are removed; every other setting is kept as written. Under `settings_win = "tao"`, a copy
    that cannot be made makes each rule of that run Failed: running on the file itself would let its silencers win.
    The why depends on the cause:
    - the settings file, or a file it `extend`s, cannot be read as text: the why of a config cctao cannot read
      (SPEC-engines-common), alone, naming the file that failed;
    - a settings file cctao cannot parse, whether or not ruff accepts it, or a copy that cannot be written:
      `cannot make the stripped copy of the ruff settings <file>: <why>`.

    That holds for the project's settings and for a Tao rule's own `config` file alike.
  - **The silenced run:** on the stripped copy, every code of `T` and `P` selected, no silencer of either side. Made
    only when either side has a silencer. A finding it gives that the reported set lacks is silenced.
  - **`settings_win = "tao"`:** codes in `T` come from a run on the stripped copy with Tao's silencers added; codes
    only in `P` come from the merged run.
  - The engines lead writes each run's arguments in ENGINES.md, from the proof at the tested ruff line.
- Without project ruff settings, the merge is Tao's rules alone plus Tao's own silencers, and ruff runs with
  `--isolated`, so no settings file above the repository's top and no user settings apply.

## 2. `cctao import ruff`
- `cctao import ruff [--rules <path>] [--dry-run]`: moves the project's ruff settings into the rule file, so one rule
  system is left.
  - **Which file:** the project's settings, the file the search finds; a rule's `config` does not choose it.
    Import never renames or cuts a file outside the repository. Rules whose `config` names another file are left
    as they are. When that folder holds more than one of the three, the search's order picks one, and import takes
    that file alone. Any other settings file the search would reach once that file is renamed or cut refuses the
    import (below): it would become the project's settings.
  - **Paths:** relative paths in the settings moved to `tao-ruff.toml`, and the globs with a `/` moved into
    `per_file_ignores`, are rewritten relative to the rule file's folder, where `tao-ruff.toml` sits, so the runs
    resolve them to the same files as before. A glob without a `/`, `*` included, is carried as written.
  - **A silencer that shares no code with any imported rule's selector** changes no finding, so it is not carried;
    the output lists it.
  - **Into the rule file:** one rule per selector entry of the project's `select` and `extend-select` (id
    `ruff-<selector in lower case>`, engine ruff, check the selector, kind quality, severity warning, fix as
    `ruff-project`'s); `ignore` and `extend-ignore` into each rule's `ignore` param where the entry and the rule's
    selector share a code; `per-file-ignores` and `extend-per-file-ignores` into `per_file_ignores` the same way.
    They share a code when the selector covers the entry (select `E5`, ignore `E501`) or the entry covers the
    selector (select `E501`, ignore `E5` or `ALL`). An entry is carried as written, never narrowed: ruff decides
    which of a selector and an ignore wins, as it did in the project's own run (How, above), so the findings stay
    as they were (The proof, below). A rule file that
    already has a ruff rule with the same check gains the params and keeps its own id, severity and fix.
  - **The other settings** (not selectors, not silencers) go to `tao-ruff.toml` beside the rule file, with every
    imported ruff rule's `config` naming it. Written only when there are any.
  - **The project's file:** `ruff.toml` or `.ruff.toml` is renamed to `ruff.toml.old` or `.ruff.toml.old`.
    `pyproject.toml` is not renamed: its `[tool.ruff]` table and every `[tool.ruff.*]` table are cut out, byte for
    byte, into `pyproject.toml.ruff.old`, and every other byte of `pyproject.toml` stays as it was.
  - **The record:** `~/.local/state/cctao/imports.jsonl` gains one line per import: the repository's top, the files
    renamed or cut, the cut tables' bytes and the byte offset where they sat, and each written file's hash. It is
    written whatever `state` says, as the install record is (SPEC-cli, WO-cli-state lists it).
  - `--dry-run` prints what it would write, rename and cut, and changes nothing.
  - Refused, exit 2, changing nothing: no project ruff settings inside the repository; a ruff rule whose `config`
    names the project's settings file, since import moves that file (the fix: remove that `config` line first); a
    `.old` name already taken;
    a rule file that does not read; a `pyproject.toml` whose ruff settings cannot be cut byte for byte, because
    some are given outside `[tool.ruff]` tables (dotted keys such as `tool.ruff.select = [...]`, or inline, as in
    `tool.ruff = { ... }`), naming the file with the why `ruff settings are given outside [tool.ruff] tables (dotted
    keys or inline under [tool]); move them into [tool.ruff] tables`, or because the cut would change any other
    setting; settings ruff itself rejects (`ruff check --show-settings` fails); ruff that
    cannot judge them (not on PATH, would not start, or stopped), with the why: not available is never clean; a
    regular file (or a link to one) at a settings name that cannot be read and that ruff reaches before the file
    the search finds (an earlier name in that file's folder, or any settings name in a folder below it, from the
    rule file's folder up), naming it, since ruff fails on it too. A folder or a dangling link at a settings name
    counts as absent: ruff skips it (proven on ruff 0.17.4); another settings file where the search would reach
    after the found one: a later name beside it (`ruff.toml` or `pyproject.toml` beside a found `.ruff.toml`), or a
    settings file in any folder above it up to the repository's top, readable or not (a regular file or a link to
    one; a `pyproject.toml` when it holds a `[tool.ruff]` table or cannot be read). Each is named, with the fix
    `remove or merge it, then import again`. Once the found file is renamed or cut, cctao's search and ruff's would
    take that file as the project's settings, and the check would no longer give the same findings (The proof).
  - The rule file is written by editing exact lines, keeping its comments; the import is checked by reading the
    result back and parsing it with `RuleFile::parse_at` before any project file is renamed or cut.
- **The proof:** after an import, `cctao check` on the same tree gives the same findings as before it, with
  `settings_win = "project"`.

## 3. Restore, and uninstall
- `cctao import ruff --restore [--rules <path>]` puts the project's ruff settings back exactly as they were: renames
  the `.old` file back, or puts the cut tables back into `pyproject.toml` at their offset, byte for byte. Where
  `pyproject.toml` has changed since, they go back after the table that preceded them, or at the end when that table
  is gone, and the command says where. It removes `tao-ruff.toml` when its hash is still the recorded one, else
  keeps it and names it. A `tao-ruff.toml` that is gone leaves nothing to remove, and nothing is said. One that is
  there but cannot be read has no hash to compare, so it is kept and named, with why it could not be read. It leaves the rule file's rules as they are and says so. The record line is closed.
- Refused, changing nothing, exit 1 naming the file and the fix, only when:
  - a renamed import: its `.old` file is gone, or a file is back at the name it goes back to (`ruff.toml` or
    `.ruff.toml`);
  - a cut import: `pyproject.toml.ruff.old` is gone; or `pyproject.toml` is gone, a link, not a regular file or
    unreadable, checked before anything is read; or `pyproject.toml` holds a `[tool.ruff]` table again;
  - a ruff file that ruff reads before the restored one: in its folder, `.ruff.toml` beside a renamed `ruff.toml`,
    or `.ruff.toml` or `ruff.toml` beside a cut `pyproject.toml`; or any settings file in a folder between the rule
    file's folder and the restored file's, the rule file's own folder included (a regular file or a link to one; a
    `pyproject.toml` when it holds a `[tool.ruff]` table or cannot be read; a folder or a dangling link counts as
    absent). The search reaches it first, so it would hide the restored settings.
  Import leaves no other settings file where the search reaches (section 2's refusals), so a file that hides the
  restored one was made since. A settings file the search does not reach never refuses a restore.
- **`cctao uninstall`** restores every import the record holds, first, before it removes anything. A restore that is
  refused stops the uninstall: nothing removed, exit 1, naming the repository and `Fix the cause above and run cctao
  uninstall again.`. A repository no longer there is named and skipped.

## Tests (rule 11)
- ZUT: the merge's reported and silenced sets for each preference, from given ruff outputs of the two runs; the
  silencer JSON; the import's rule-file text from given settings; pyproject cut and put back byte for byte.
- ZIT, on a throwaway Python project the test makes, with ruff at its tested line: the merge under both preferences;
  import then check gives the same findings; restore then a byte comparison of the project's files; uninstall
  restoring under a HOME the test made.

## Not chosen
- cctao resolving ruff's globs and selectors itself: ruff's own resolution is the answer, so ruff does it.
- A `check = "config"` rule (designer's earlier pick): Bob chose the merge and the import.
