# SPEC rules (2026-11-17)

Governed by: MISSION-temperare-2026-11-16.md (What 1, 2, 5; What it must match 3, 4, 5, 6; Done 3, 5) and
CHARTER-tao.md (what it does 4; always true 7). rules owns
the rule file and the shared types: Rule, Exception, Finding. It depends on no workspace crate and runs nothing.
External crates allowed: `serde`, `toml` (with spans), `globset`.

## WO-rules-1: the rule file
- Name and place: `tao.toml` at the root of the repository or kit it governs. The caller passes the path.
- Format, version 1:
```toml
version = 1
settings_win = "project"         # optional: project | tao; who wins over an engine's own settings

[kits.core]                      # optional: a named set of paths
paths = ["Sources/Core/**", "crates/core/**"]

[[rule]]
id = "no-stored-bool"            # unique, [a-z0-9-]+
engine = "ast-grep"              # one of the engine names (WO-rules-4, the Engine enum)
check = "rules/no-stored-bool.yml"   # what the engine is asked: a lint name, a code, a rule file
config = ".swiftlint.yml"        # optional: the engine's own configuration, pointed at, never copied
paths = ["**/*.swift", "**/*.rs"]   # include globs, relative to the rule file's folder; default all
exclude = ["**/generated/**"]    # optional
kits = ["core"]                  # optional: also limited to these kits' paths
severity = "error"               # error | warning | watch (WO-rules-9)
fix = "Store a bitmap field; expose the Bool as a computed accessor."   # required: a refusal names the fix
library = "BitmapKit"            # optional: the house library to use instead (ADR 0072)
sample = "Sources/Core/Order.swift"   # optional: where to see it used, a repository path or a URL (ADR 0072)
params = { entity_types = ["Order", "Invoice"] }   # optional: free table handed to the engine adapter

[[exception]]
rule = "no-stored-bool"
path = "Sources/Core/Legacy.swift"   # one file, exact
what = "isArchived"              # optional: matches only findings whose `what` contains this text
reason = "migration ships in 2.4"
approved = "Ana Lima <ana@example.com>"   # required: who approved it; an email, when [approvals] is set (WO-rules-10)
expires = "2027-03-31"           # required: the last day it holds, in UTC (Tao plan step 4.3)
```
- No line numbers in an exception: they drift. No rule or exception lives anywhere else (mission 4).
- Every exception ends (CHARTER-tao, always true 4: "An exception names the rule, the reason, who approved it and
  the date it ends"). Since zone/rules 21e5effc `expires` is required; before, it was
  optional and an exception without it never ended.

## WO-rules-2: read and check
- rules reads no disk (ADR 0074): the caller reads the rule file's text through `ports::Files` and hands it to
  `RuleFile::parse_at` (below); `Problem { line, col, what, fix }` from the toml span.
- Problems: unknown key; unknown engine; duplicate or malformed id; missing `fix` or `check`; bad glob; a kit named
  but not defined; an exception for an unknown rule; an exception missing `reason` or `approved`; an exception
  missing `expires`, one Problem at its `[[exception]]` header (what "[[exception]] is missing `expires`", fix "Add
  `expires = "YYYY-MM-DD"`, the exception's last day (UTC), to this [[exception]]."), or with one that is not a
  real date; `version` absent or not 1; a `check`, `config` or `params.allow` string beginning with `-`, or a
  `params.ignore` selector, `params.per_file_ignores` glob or selector beginning with `-` (SPEC-engine-settings). All
  problems are reported, not the first only. A rule file read at a base (`cctao rules --loosened`) is read as strictly
  as today's: no reader is lenient.
- **Globs are literal outside glob syntax** (tao 7, rules-glob-literal). In `paths`, `exclude`, an override's
  `exclude` and a kit's `paths`, a character with no glob meaning (a trailing `$`, say) matches itself, never every
  path. A glob that does not compile (an unbalanced `[`) is a Problem naming the pattern and its rule, kit or override,
  never a rule silently dropped. Each of the four places has a failing case.
- **`[refusal_overrides]`** (ADR 0141, ADR 0144): the rule file's table of refusal settings (SPEC-cli, Each refusal
  cctao imposes has its own override). It is a table apart from `[[override]]`, which changes a set's rule. Each key
  must be a setting a rule file may set: `ast_grep_rule_hard_linked`, `ast_grep_rule_outside_folder` or
  `ast_grep_rule_through_links` (ADR 0146; SPEC-engines, ast-grep check path). A key that names a setting of the user's config
  (`records_through_links`, `install_record_through_links`, `config_through_link`) is a Problem at the key: what
  "`<key>` guards the user's home folder, so a rule file cannot set it", fix "Set it under [refusal_overrides] in
  your own ~/.config/cctao/config.toml, or remove it here." Any other key is a Problem at the key: what "unknown key
  `<key>` in [refusal_overrides]", fix "Remove it." A value other than `true` or `false` is a Problem at the value,
  beside the key's own, so such a value under a home setting or an unknown key gives two Problems.
  `RuleFile::refusal_overrides() -> Vec<String>` gives the settings set to `true`, in name order.
  - **`rules::HomeSetting`** (ADR 0144) is the one home of the user's config's setting names (house rule 1): `enum
    HomeSetting { ConfigThroughLink, InstallRecordThroughLinks, RecordsThroughLinks }`, in name order, with
    `HomeSetting::ALL` in the same order, `name(self) -> &'static str` (`config_through_link`,
    `install_record_through_links`, `records_through_links`) and `from_name(&str) -> Option<HomeSetting>`. rules' check of `[refusal_overrides]` and cli's reader of the
    user's config both take the names from it.
  - **`rules::RuleSetting`** (ADR 0146) is the one home of the rule file's setting names, built as `HomeSetting` is:
    `enum RuleSetting { AstGrepRuleHardLinked, AstGrepRuleOutsideFolder, AstGrepRuleThroughLinks }`, in name order,
    with `RuleSetting::ALL` in the same order, `name(self) -> &'static str` (`ast_grep_rule_hard_linked`,
    `ast_grep_rule_outside_folder`, `ast_grep_rule_through_links`) and `from_name(&str) -> Option<RuleSetting>`.
    rules' check of `[refusal_overrides]` and engines' check of a setting both take the names from it.
- **Matching keeps case** (ADR 0140). The globs in those four places, and an exception's `path`, match a path with
  its case as written, on every file system: `src/**` does not match `Src/main.rs`, even on a case-insensitive
  volume. So a check gives the same answer on a Mac and in CI.
- **A rule whose kits declare no paths is a Problem** (ADR 0140). A kit declares no paths when it has no `paths` or
  `paths = []`. A rule whose `kits` names only such kits checks nothing, so it is a Problem at its `kits` key: what
  `rule "<id>" is limited to kits that declare no paths, so it checks nothing`, fix ``Give one of its kits paths, or
  remove `kits` from rule "<id>".``, the id quoted as in every Problem that names a rule. A kit that declares no paths and that no rule's `kits` names is not a Problem: it is
  a placeholder. `outside_kits` naming such a kit is not a Problem either, since it narrows nothing.
- **Limits** (ADR 0140). The rule file has two limits, both its libraries': globset's size limit on a kit's, a
  rule's or an override's patterns together (a Problem, above) and toml's nesting depth (a TOML error, so one Problem). cctao adds no
  limit of its own on the file's size, the number of rules, kits or exceptions, a string's length, or how far ahead
  an exception's `expires` lies: a real date in any year holds. A ceiling added later is a setting the user can
  change, and passing it is a Problem, never a file read in part.
- Paths in the file are relative to its folder; the type exposes that folder.

## WO-rules-3: scope and exceptions
- Engine settings (SPEC-engine-settings): `SettingsWin { Project, Tao }`, `Project` the
  default, read into `RuleFile.settings_win` from the top-level `settings_win`. `Rule::ruff_ignore() -> Vec<String>`
  and `Rule::ruff_per_file_ignores() -> BTreeMap<String, Vec<String>>` give a ruff rule's `params.ignore` and
  `params.per_file_ignores`, each empty when absent (a leading `-` is a Problem at read, WO-rules-2).
  `LooseningKind::SettingsWinChanged` (`settings_win_changed`) is listed when the base's and now's `settings_win`
  differ, either way (SPEC-baseline, What a change loosened).
- `Rule::applies(&self, file: &RelPath) -> bool`: in `paths`, not in `exclude`, and in a listed kit when `kits` is set.
- `glob_capture(glob: &str, path: &str) -> Option<String>`: the text a glob's `<name>` placeholder stands for in a
  path, for engines' resolve mode (SPEC-declared-resolutions). The glob is in the same dialect as `paths`, literal
  outside glob syntax (WO-rules-2). `<name>` is one non-empty run of characters within one path component. When
  several splits fit, `<name>` begins as late as the path allows and then takes the most it can: `test_*<name>.py` on
  `test_a_b.py` gives `b`, and `<name>*` on `abc` gives `abc`. `None` when the glob does not match the path, holds
  `<name>` more than once, or holds it only inside a bracket expression or after a backslash.
- `RuleFile::exception_on(&Finding, Date) -> Option<&Exception>`: the first exception in file order with the same
  rule, the same path and `what` contained if given, that holds on that day (through its `expires` day, UTC); the
  caller passes the day, so this crate reads no clock. `exception_for`, which did not judge the date, is gone: no
  caller was left.
- `RuleFile::exceptions_in_force(day: Date) -> usize`: how many exceptions hold on that day, for the report's count
  (mission 4).

## RuleFile and Date: the rest of the public surface (xxqpztol#1)
A RuleFile holds its rules, its set-aside rules (`not_applicable_rules`, the rules that do not apply here) and its
exceptions. Each item below is pure: it reads no disk and no clock.
- `RuleFile::new(folder: PathBuf) -> RuleFile`: an empty rule file whose paths are relative to `folder`: no kits,
  owner, rules, set-aside rules, exceptions, approvals, baseline sets or retired ids, and `settings_win` Project.
- `RuleFile::parse(text: &str, folder: &Path) -> Result<RuleFile, Vec<Problem>>`: parses `text` as the rule file in
  `folder`, taking its `baseline` sets from those built into `cctao`. A TOML syntax error is one Problem at its
  place; otherwise every check runs and the Problems come sorted by line and column. `rules` holds the taken sets'
  applicable rules with their `[[override]]`s applied, then the file's own. A set rule turned off is left out, and
  one missing a required param is set aside instead.
- `RuleFile::rules_in_order(&self) -> Vec<&Rule>`: the rules and the set-aside rules together, by `position`: the
  taken sets' rules in `baseline` order, each set-aside rule in its place, then the file's own. Rules sharing a
  position keep the rules first.
- `RuleFile::folder_of(path: &Path) -> &Path`: the folder a rule file at `path` belongs to: its parent, or `.` when
  the parent is empty or absent (a bare name, `/`, an empty path). The one home of that answer (house design rule 1).
- `RuleFile::parse_at(path: &Path, text: &str) -> Result<RuleFile, Vec<Problem>>`: parses `text` as the rule file at
  `path`, with `RuleFile::folder_of(path)` as its folder.
- `RuleFile::folder_in(&self, base: &Path) -> PathBuf`: the rule file's folder joined onto `base`.
- `RuleFile::rule(&self, id: &str) -> Option<&Rule>`: the rule with that id; set-aside rules are not searched.
- `RuleFile::has_rule(&self, id: &str) -> bool`: true when a rule or a set-aside rule has that id.
- `RuleFile::is_watch(&self, id: &str) -> bool`: true when `rule(id)` exists and its severity is `watch`.
- `RuleFile::is_set_aside(&self, rule: &Rule) -> bool`: true when `rule` is one of this file's set-aside rules (the
  same item, not an equal one).
- `RuleFile::rule_with_check(&self, engine: Engine, check: &str) -> Option<&Rule>`: the first rule, in file order,
  with that engine and that exact `check`.
- `RuleFile::engines(&self) -> Vec<Engine>`: the engines the rules name, each once, in the order first named.
- `RuleFile::has_engine(&self, engine: Engine) -> bool`: true when a rule names that engine.
- `RuleFile::rules_of_engine(&self, engine: Engine) -> Vec<&Rule>`: the rules naming that engine, in file order.
- `RuleFile::all_rules_of_engine(&self, engine: Engine) -> Vec<&Rule>`: the same, then the set-aside rules naming it.
- `RuleFile::cut_to_kind(&self, kind: Kind) -> RuleFile`: a copy keeping only the rules and set-aside rules of that
  kind; exceptions are kept.
- `RuleFile::cut_to_ids(&self, ids: &[String]) -> (RuleFile, Vec<String>)`: a copy keeping only the rules whose id is
  in `ids` (set-aside rules and exceptions are kept), and the ids that name no rule, each once, in the order given.
- `RuleFile::has_exception(&self, exception: &Exception) -> bool`: true when an equal exception is in the file.
- `RuleFile::split_exceptions(&self, day: Date) -> (Vec<&Exception>, Vec<(&Exception, Date)>)`: the exceptions that
  hold on `day`, and the ones that have expired by then, each with its `expires` day; file order in both.
- `RuleFile::exceptions_expired(&self, day: Date) -> Vec<&Exception>`: the exceptions that do not hold on `day`, in
  file order; an exception with no `expires` is never listed.
- `RuleFile::without_exceptions(&self, drop) -> RuleFile`: a copy without the exceptions equal to any in `drop`.
- `Date::new(year: u16, month: u8, day: u8) -> Option<Date>`: `Some` only for a real Gregorian day, years 1 to
  9999.
- `Date::parse(text: &str) -> Option<Date>`: `Some` only when `text` is exactly `YYYY-MM-DD` in ASCII digits and
  names a real day.
- `Date::from_unix_secs(secs: u64) -> Date`: the UTC day holding that second; seconds past the end of 9999-12-31 give
  9999-12-31.
- `Date::unix_secs(self) -> Option<u64>`: the first second of that UTC day; `None` before 1970.
- `Date::year(self) -> u16`, `Date::month(self) -> u8`, `Date::day(self) -> u8`: the parts of the date.
- `Scope::excludes_every_path(&self) -> bool`: true when one of the scope's excludes is made only of `**` parts,
  optionally ending `/*`, so the rule matches no file whatever the folder holds (SPEC-baseline, Which rules apply).
  For a rule read from the rule file the excludes include its outside kits' paths, so an outside kit at `**` gives
  true too. A scope built by `Rule::new` gives false.

## WO-rules-5: an empty `what` is a Problem
- An exception whose `what` is present but empty, or only whitespace, is reported by WO-rules-2 as a Problem
  ("empty what; omit the key to match every finding of the rule at this path").
- Omitting `what` still means every finding of the rule at the path.

## WO-rules-6: rule kind and finding owner (mission Must match 9, Done 7)
- Rule key `kind = "quality" | "security"`, default `quality`. `Kind` enum; the finding's `kind` is its rule's kind
  (replaces the constant `"rule"` in WO-rules-4).
- Owner: top-level `owner = "<name>"` (the repository's or kit's zone), and optional `owner` on each `[kits.<name>]`.
  `RuleFile::owner_for(path)`: the owner of the first kit, in file order, whose paths hold it; else the top-level owner.
  A rule file with a `security` rule and no top-level `owner` is a Problem.
- `Finding` gains `owner`. Severity and location are already there.
- `RuleFile::rules_of_kind(Kind)`: the selection a run of the security rules alone uses (the cli asks it).
- The exit code for a run whose only findings are security is the cli's, not this crate's.

## WO-rules-7: RuleOutcome
- `RuleOutcome`: `Findings(Vec<Finding>)`, `NotAvailable { rule, engine, why }`, `Failed { rule, engine, code:
  Option<i32>, stderr: String, errors: Vec<String> }`. Built by engines, read by report; here because report must
  not depend on engines (mission Layout). `errors` holds the lines the report always keeps after the tail of
  `stderr` (SPEC-report, ADR 0126). It is empty for every failure SPEC-engines does not name as filling it. It has no serialized form: what cctao writes for a rule's outcome is cli's output
  (ADR 0096).

## WO-rules-8: outside a kit (mission Must match 10, Done 8)
- Rule key `outside_kits = ["<kit>", ...]`: the rule applies only to files in none of those kits. `Rule::applies`
  gains the test; a kit named here but not defined is a Problem (as for `kits`).
- With it, "symbol or command X is named only inside kit Y" is one ast-grep rule matching X, `outside_kits = ["Y"]`.
- "Exported and unused outside the kit" is a `ting` rule (`check = "unused-export"`, `kits = ["Y"]`): NotAvailable
  until Ting defines it (SPEC-engines, ting), never clean.
- Later (mission Must match 11, default kept): "a test filed as a ZUT reaches only pure code" is a ting rule of
  the same form; no new rule-file key is needed. Opened after item 10's two rules. Pure code of a kit below the
  test's own counts, within two limits that are part of the rule: only what that kit exports, and only downward.
  "Below" will need the kit order stated in the rule file; that key is designed when the rule opens.
  Changed (plan `25-PLAN-test-economy-2026-11-20.md` section 4; objective item 2.6): the rule reports
  only tests a change adds (`only_with_base = true`), its fix text is "file it as a ZIT; do not fake, and do not
  split", and it is never run over tests that have landed. The study found that applying a new definition of a test
  group to landed tests grew the suite by 7,094 lines.

## WO-rules-9: the watch severity (Tao plan step 4.2; CHARTER-tao, always true 7)
- `severity = "watch"` is a third severity, `Severity::Watch`, serialized `watch`. A repository's own `[[rule]]` may
  take it, and an `[[override]]` may put a set's rule on watch, since an override may change a set rule's severity
  (CHARTER-tao, what it does 4). Anything else in `severity` stays a Problem.
- A watch rule runs. Its findings go into the telemetry alone: they are reported to no one and never change the exit
  code (report, SPEC-report WO-report-5; cli, SPEC-cli WO-cli-2 and WO-cli-5).
- `cctao rules --loosened` ranks error above warning above watch, so error or warning moved to watch is "a severity
  lowered" (SPEC-baseline, What a change loosened), and watch moved up is not a loosening.
- A watch rule's run is not counted in tokens saved (SPEC-savings): nobody would have read its raw output.

## WO-rules-10: approvals that can be checked (milestone tao 10, ADR 0012)
An exception's `approved` names who approved it (CHARTER-tao, always true 4). Where the repository asks for it, cctao
checks that name against git: the commit that made the exception must be the approver's.
- **The switch:** a top-level table in the rule file.
```toml
[approvals]
by = "author"        # or "signature"
```
  - `by = "author"`: the commit that made the exception has the approver's email as its author's email.
  - `by = "signature"`: git judges that commit's signature good, and its signer names the approver's email.
  - Without `[approvals]`, `approved` is text that cctao shows and does not check, as before.
- **The approver:** the email in `approved`, written `Name <email>` (the text inside the last `<` and `>`) or as the
  bare email. A bare email has one `@` and no white space. With `[approvals]`, an exception whose `approved` holds no
  email is a Problem at its `approved`: what "approved names no email", fix "Write the approver as `Name <email>`,
  the email they commit or sign with." A `by` that is neither word, and any other key in `[approvals]`, are Problems.
- **Emails are compared** with ASCII case ignored, as git stores them: `.mailmap` is not applied.
- **Which exceptions are checked:** those a change brings, judged against a base:
  - the ones `--loosened` lists as `exception_added` or `expiry_later`;
  - one whose approver is new (ADR 0023): the base has exceptions that cover it (the same rule and path, and its
    `what` or none, as `--loosened` matches them), and none of them names its approver's email, compared as emails
    are. An `approved` with no email names none, so free text at the base made an email now is a new approver. A new
    name with the same email (`Ana L. <ana@example.com>` for `Ana Lima <ana@example.com>`) is not. Naming an approver
    is giving an approval, so it is checked as an added exception is. `--loosened` does not list it: it lets
    through nothing the base did not.

  Every other exception the base already holds came in through an earlier change and is not checked again. Without a
  base, nothing is checked (SPEC-report WO-report-2).
- **Whose `[approvals]` governs:** the base's when the base has one, else now's. A change cannot switch off, or
  soften, the check that judges it. Its own `[approvals]` change is a loosening (`approvals_weakened`, below).
- **The commit that made an exception:** among the commits the head reaches and the base does not (ccvcslib's
  `commits_between`), the last one, not a merge, whose rule file holds the exception with every field as now while
  its parent's does not. The exception is not verified when:
  - no commit holds it: `not committed`;
  - no commit that is not a merge made it: `made in a merge`;
  - its `approved` names no email: `approved names no email`. Only a rule file read without `[approvals]` lets that
    through (above, the approver), so it happens when the base's table governs and now's file has none;
  - under `author`, that commit's author email is not the approver's: `author <email> is not the approver
    <email>`;
  - under `signature`, git does not judge its signature good: `no good signature`. Good is git's `G` alone
    (ccvcslib's `SignatureVerdict::Good`): a good signature by a key the repository trusts. A good signature by a
    key of unknown validity (`U`; for ssh, one the allowed-signers file does not name) is not good here, since anyone
    can make a key that names any email; nor is one that has expired (`X`), or one by an expired or revoked key
    (`Y`, `R`);
  - under `signature`, the signer names another email: `signed by <signer>, not the approver <email>`. The
    signer's email is read as the approver's is (the text inside the last `<` and `>`, or the bare email; for ssh
    the allowed-signers principal) and compared as emails are.
- **Who reads git:** cli, through ccvcslib, as it reads the base rule file for `--loosened` today (SPEC-cli WO-cli-1).
  It hands report each checked exception's verdict. rules reads no git and runs nothing. It gives the `[approvals]`
  table, the approver's email, and which exceptions a change brings (the loosened comparison, and the new
  approvers).
- **What git must answer:**
  - each commit between the base and the head, and each commit's author, from ccvcslib's `commits_between` and
    `commit_details` (v0.3.0 and later; Tao's pin is v0.6.2 since develop d932f45);
  - a commit's signature verdict and its signer, as `git log -1 --format=%G?%n%GS` gives them, from ccvcslib's
    `commit_signature` (v0.5.0 and later).
- **Not decided here:** who may approve. As SPEC-baseline says of `--loosened`, cctao reports and the caller decides.
  A list of allowed approvers is held for Bob's next review.
- Tests (rule 11): ZUT: `[approvals]` read with each `by` and refused with another word or key; the approver from
  `Name <email>`, from a bare email, and none from free text (a Problem only under `[approvals]`); the base's table
  governs over now's; an exception whose approver's email is new is brought (from another email, and from free
  text), and one whose name alone changed is not. cli's tests of the git side are in SPEC-cli WO-cli-1.

## WO-rules-4: the types
- `Engine` enum, each variant named in the rule file as shown: Clippy `clippy`, SwiftLint `swiftlint`, Ruff `ruff`,
  AstGrep `ast-grep`, Ting `ting` (`tessera`, its old name, is an unknown engine
  like any other name, ADR 0113; the Rust variant is `Engine::Ting`, ADR 0151); wave 1's
  GolangciLint `golangci-lint`, Pylint `pylint`, ClangTidy
  `clang-tidy`, ShellCheck `shellcheck`; and Git `git` and the later waves' Vulture, Periphery, Gitleaks, CargoAudit
  `cargo-audit`, Eslint, Mypy, Pmd, Detekt, Rubocop, Phpstan, Dart, Markdownlint, Yamllint, Actionlint, Hadolint,
  Vale, Stylelint, Sqlfluff (each named in lower case) (rules-engine-variants; each not available until its adapter
  lands, SPEC-engines-common); CargoMetadata `cargo-metadata` and SwiftPackage `swift-package`, the layer direction
  (SPEC-scripted-checks, WO-engines-layers);
  later waves add theirs the same way;
  `name(self) -> &'static str`, the engine's name as the rule file writes it.
- `Severity`: Error, Warning, Watch (WO-rules-9).
- `Finding` (mission 6, codeteam's finding fields): `rule` (id; also the `Reason:` tag), `engine`, `kind`
  (the rule's kind, WO-rules-6), `severity`, `path`, `line`, optional `col`, `what` (the engine's message),
  `fix` (the rule's fix text), `library` and `sample` (the rule's, each null when the rule has none; ADR 0072).
  Serde-serializable; field names are the JSON names.
- **`library` and `sample`** (Bob 2026-12-21, ADR 0072): optional rule keys on any rule, a repository's own or a
  set's, and keys an `[[override]]` may set on a set rule, the override's value replacing the set's. Each is a
  string; any other type is a Problem at the key. `sample` is a repository path or a URL, and is never checked to
  exist: the rule reports, it never refuses. They change no finding, so `--loosened` never lists them
  (SPEC-baseline, What a change loosened).
- `Availability` is not here: "not available" is the engines crate's answer.

## Tests (rule 11)
- ZUT: parse and check on in-memory text, one case per Problem above; applies() over globs, excludes and kits;
  exception matching with and without `what`; `glob_capture`, one case per sentence of its line in WO-rules-3. No
  filesystem beyond what the code under test reads.
- ZUT, watch (WO-rules-9): `severity = "watch"` read in a `[[rule]]` and in an `[[override]]`; another word is a
  Problem; `--loosened` lists error to watch and warning to watch as lowered, and watch to warning as nothing.
- ZUT: `folder_of` for a nested path, a bare name, `/` and an empty path.
- ZIT: parse a rule file's text with `parse_at` at a path in a temp folder and resolve paths against it.
