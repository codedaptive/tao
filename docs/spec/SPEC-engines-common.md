# SPEC engines-common: the linters of the common languages (2026-11-20)

Governed by: the mission as of 2026-11-20 (Fixed inputs, "The linters of the common languages are part of
Temperare"; What it must match 3, 5, 6, 9, 12; Done 9); note 17 sections 1 and 4; note 16 rows 1.12, 1.17.
Milestone M7. Lanes: engines (most), rules (two types), report (versions), cli (output), orc (docs). The baseline is
SPEC-baseline.md.

## The order in which the linters come (designer's call; dead code moved to wave 2)
Each wave is a group of work orders that can run side by side. A wave does not wait for the one before it to land,
except that every adapter waits for WO-engines-entry.
0. **The contract:** WO-engines-entry (the engine entry, the SARIF reader, versions, the "too old" rule),
   WO-engines-shared-runs.
1. **Bob's table of 2026-11-17:** golangci-lint (Go), Pylint (Python, deeper), Clang-Tidy (C, C++, Objective-C).
   ShellCheck (shell) joins this wave because it is already installed and proves an own-JSON reader beside SARIF.
   OCLint is dropped: it cannot be installed on this Mac, and Clang-Tidy checks Objective-C.
2. **Code nothing uses:** vulture (Python), Periphery (Swift). Right after wave 1: dead code is the first thing an
   agent copies (SPEC-baseline, row 1.14).
3. **Security,** so `cctao check --kind security` has something behind it before anything is published: gitleaks
   (secrets, any language) and cargo-audit with `--no-fetch` (Rust dependencies, against a local advisory database).
4. **The most-used languages not yet covered:** ESLint with typescript-eslint (JavaScript, TypeScript, carrying
   pstack's TypeScript rules), mypy (Python types), PMD (Java), detekt (Kotlin), RuboCop (Ruby), PHPStan (PHP), the
   Dart analyzer (Dart).
5. **Prose, configuration and the remaining languages:** markdownlint, yamllint, actionlint (GitHub workflows),
   Hadolint (Dockerfiles), Vale (prose), Stylelint (CSS), SQLFluff (SQL).

Why this order: Bob's table comes first because it was asked for on 2026-11-17 and never built. Dead code next,
because it is what agents copy (note 16, 1.14). Security then, because rule 12 makes publishing the one
gate, and nothing behind `--kind security` looks at secrets or dependencies today. Then the languages by how many
repositories hold them, and prose last.

## Not taken now (each a line in Bob's answer; held for Bob)
- **pip-audit and Semgrep's stock rules:** both reach the network on every run (pip-audit asks an online database;
  Semgrep's stock rules come from its registry). The mission says nothing in daily work reaches the network. ast-grep
  already serves shape rules offline. A Python dependency check returns with an offline database.
- **Pyright:** mypy stands for Python types. One type checker per language.
- **Checkstyle and SpotBugs:** PMD covers Java first. SpotBugs reads compiled bytecode, so it needs a build.
- **Cppcheck:** Clang-Tidy covers C and C++ first.
- **The .NET analyzers (C#):** they run inside `dotnet build`, a build of the project. A later order, with its own
  question of what a check may build.
- **A link checker:** external links reach the network. Later, for links inside the repository only.

## WO-engines-entry: one entry per engine (engines)
- **An engine is one entry:** its name in the rule file, the program, the fixed arguments, how `check` picks a rule
  (a code or a list of codes passed as an argument, or a config file of the engine's own), which `params` it accepts
  and how each reaches the engine (an argument, or a setting in a temporary configuration cctao writes and removes),
  how the version is read, and its reader. A rule file names an engine, never a command line, and a param is never
  passed through as an argument the rule file wrote (the check for a leading `-` stays, SPEC-rules WO-rules-2).
- **Readers:** one SARIF 2.1 reader serves every engine that prints SARIF. An engine without SARIF has its own small
  reader. Every reader turns the run's output into the same hits the four adapters make today.
- **The four engines there today become entries** with their own readers as they are. Behaviour does not change, save the
  unknown check and the unaccepted param below; their other tests stay green. No partial migration: after this order, every engine is an entry.
- **The version:** each engine's version is read once per `cctao check` (a probe; it does not count toward tokens saved)
  and the report records it per engine (report: `engines: [{engine, version}]` in JSON; one line in text).
  Where an engine's reader takes the version as a word of the probe's output (engines' `version_word`, the shared
  reader): from a probe that exited 0, the first word of the first non-blank line of stdout that starts with a
  digit, or with `v` and then a digit, with that `v` dropped and any `,` or `)` at its end removed (ADR 0077). So
  `actionlint v1.7.12` reads as `1.7.12`, which is what the report records and what Tested versions only compares.
  cli's validation reader reads a version word the same way.
- **Tested versions only** (milestone tao 10, ADR 0015; Bob's outside review, 2026-12-02: "a pinned, tested version range
  per engine, with its acceptance examples run against each supported version; a version outside the range is 'not
  available', never a silent different answer"):
  - **The range:** each entry carries the release lines it is tested on, each a major and minor version (`0.17` for
    ruff 0.17.4, `23.1` for clang-tidy 23.1.6, `0.1` and the toolchain's minor for clippy). A line is in the list
    only when the engine's acceptance examples passed at a version of that line on a proof machine (SPEC-accept,
    WO-orc-accept-versions). The list is pinned in the code, so it changes only with a cctao release. A patch release
    within a tested line counts as tested: engines put rule changes in their minor releases.
  - **Newer than tested warns and runs** (Bob, 2026-12-10, through creator #6519: "An engine version newer
    than tested should warn and run, not exit 3"; ADR 0031; a weekly engine update must not break every check). A version above
    the newest listed line runs as a tested one would. "Above" is read only from a version whose major, minor and
    any patch parts are all numbers, compared part by part with the newest line; a version with any other part
    (`0.17.4-dev`) or fewer parts than the line is not above: when it is in no listed line, it is older than tested
    (below), since a version cctao cannot read is no evidence that it is newer. Each command gives one warning per
    engine that ran (`cctao check`, `cctao baseline test`) or that it found (`cctao rules`; ADR 0048) on
    stderr, `cctao: warning: <engine> <version> is newer than cctao <cctao version> was tested with (<lines>); its
    findings may differ` (engines gives the text, cli prints it), and the report's engines entry carries `"tested": false` in JSON (`true` for a listed line; SPEC-report, The engines entry)
    and ` (untested)` after the version in text. The exit code is what the findings make it.
  - **Older than tested warns and runs too** (Bob, 2026-12-11, through creator #7701: "an engine older than the
    tested line, like a newer one, warns and runs (the newer-engine policy, ADR 0031, now covers older too); not
    available only when the engine lacks a flag or feature the rule uses, named in the message"; ADR 0041; built after
    the stop lifts). It replaces "outside the range is not available". A version in no listed line and not above the
    newest runs as a tested one would, with the warning `cctao: warning: <engine> <version> is older than cctao
    <cctao version> was tested with (<lines>); its findings may differ`, `"tested": false` and ` (untested)`, as for
    a newer one. A version the probe cannot read runs too, with `cctao: warning: cannot read <engine>'s version;
    its findings may differ`.
  - **Not available only for a missing flag or feature:** the engines lead records, per engine, each flag and
    feature cctao's runs use and the oldest version that has it, in the code and in ENGINES.md, from the engine's
    own release notes. A version read below that oldest version makes each rule that uses it NotAvailable, before it
    runs, with the why `<engine> <version> lacks <flag or feature>, which cctao uses for this rule; install <engine>
    <oldest version> or later`, exit 3. A version cctao cannot read is not judged against them; a flag it rejects
    then shows as that run's failure (Failed, exit 5), never as clean.
  - **One answer everywhere** (ADR 0045): a rule's verdict is one answer in `cctao rules`, `cctao check` and `cctao
    baseline test`, and an engine's is one answer in the report's engines line. Two calls give them, and the engine's
    version probe runs once per engine per command, or per run in `cctao baseline test`, which writes into the folder
    between runs (SPEC-engines; ADR 0135):
    - `rule_availability_in` judges one rule, applying every row above that the rule uses, its check's code
      included (below). `cctao check` gives the same NotAvailable before the rule runs.
    - `availability_in` judges the engine, applying only the rows every rule of the engine uses. An engine Available
      in the engines line can still have a rule that is NotAvailable; that rule's own line says why.
  - ENGINES.md lists each engine's tested lines, from the list in the code.
  - Tests (rule 11): ZUT: a version in a listed line, a patch of it, the line below, the line above (runs, warns,
    `tested` false), a line between two listed lines and one below every listed line (each runs, warns older,
    `tested` false), a version below a flag's oldest version (that flag's rules not available), and an unreadable
    version, each with its verdict and why; `rule_availability_in` and a check agree for each rule.
- **Too old is not available:** a rule whose `check` the installed engine does not know is NotAvailable, with a why
  naming the engine, its version and the check. This holds for every engine whose checks are names it knows (all but
  ast-grep and Ting, below): today clippy's unknown lint is Failed,
  and swiftlint and ruff are no different; each becomes NotAvailable.
- **A param the engine does not take is Failed:** the rule is Failed, with a why
  naming the param and the params its engine accepts. Today ruff and swiftlint drop such a param silently; that is a
  rule that checks less than it says, so this is the one change in behaviour the four engines take in this order.
  For ast-grep, a param its rule YAML never names is a param not taken, so Failed.
- **An engine that never says it does not know a check** (ShellCheck first):
  a well-formed check it does not have would run, match nothing and read clean, so the adapter carries the list of
  the engine's codes, copied once from the engine's source at a stated version when the adapter is written (never
  fetched at run time). A well-formed check outside the list is NotAvailable, and its why says whose list it missed:
  `<engine> <version>: <check> is not in cctao's list of <engine> codes (taken from <engine> <list version>)`,
  so a code newer than cctao's list reads as cctao's gap, not the engine's. Updating the list is a code change in engines.
  Each code in the list carries the oldest release that has it, from the engine's source or release notes (for
  markdownlint, the oldest markdownlint-cli2 release bundling a library that has it, since the probe reads the CLI).
  That is the code's entry in the flag-and-feature table above: an installed version read below it makes a rule
  using that code NotAvailable, with that table's why (`<engine> <version> lacks <check>, which cctao uses for this
  rule; install <engine> <oldest version> or later`). There is no floor over the whole list: an engine older than the
  release the list was taken from runs every code it has, with the older-than-tested warning (ADR 0041). `cctao
  check` and `rule_availability_in` apply it alike; `availability_in`, which judges the engine, does not.
  A malformed check (for ShellCheck, not `SC` and digits) is Failed, as before. Each later engine that cannot report
  an unknown check takes the same shape; an engine whose check is the repository's own file (ast-grep) does not.
- **ast-grep has no unknown-check path:** its check is the repository's own YAML, not a name
  the engine knows or not, so there is nothing to call too old; a YAML the engine rejects stays Failed. Ting is the
  same for now.
- **New engines arrive with their entry** (engines-entry-total, develop ec9844e): a variant and its entry land in
  one change; `entry_of` matches every variant, so a variant without one does not compile. An expand stage that
  lands a variant before its adapter still lands an entry with it: a placeholder entry whose `never` is set, as
  Ting's is, with the why `no adapter for <name> in this build`, so a rule naming it is not available, never
  clean, until the adapter replaces the placeholder (the contract).
- **A finding with no line:** held out of this order and done as expand and contract: (a) rules adds a constructor
  and a `line()` accessor; (b) engines, report and cli move to them; (c) rules makes the field an Option. JSON
  `"line": null`; text prints the path alone. Only cargo-audit waits on it.
- **A finding with no line under `--base`:** by the comparison, the default (SPEC-report WO-report-3; milestone
  tao 10, ADR 0011), it is new when the base's run of its rule gives no finding with the same path and the same
  `what`. So a cargo-audit advisory is new when the change brings in the affected version, whatever lines the lock
  gained or lost. One already true at the base (an advisory published since, against an unchanged lock, or a
  version the change leaves as it was) is old, since the base's run with the same local database finds it too.
  Under `--added-lines` (report, `keep_added`) it is new when its file has at least one added line since the base,
  or the file is untracked or added since the base; a lockfile that only lost lines brings none. A run without
  `--base`, such as the publishing step's `--kind security`, still reports every one.
- Tests (rule 11): ZUT: the SARIF reader on fixed SARIF (results, rule ids, regions, a result with no region, an
  empty run); each entry's command from a rule; params to arguments and to a temporary config; the version parsed
  from fixed output; an unknown check is NotAvailable for each engine that names its checks; an ast-grep YAML the engine rejects is
  Failed; a param (for ast-grep, one its YAML never names) the engine does not take is Failed
  with its why; `entry_of` gives an entry for every `Engine` variant (entry_of_tests' table). ZIT: each existing
  engine on files the test made, as today.

## WO-engines-shared-runs: rules that share one engine run (engines)
- Rules that name the same engine with the same `config` and the same params share one run, with the union of their
  checks. Each finding goes back to every rule whose check it answers, then each rule's own paths, kits and
  exceptions apply as now.
- What cannot share: different `config` or params (clippy's `allow` list is a param), and an ast-grep rule whose YAML
  takes params. The lane groups what is compatible and runs the rest one at a time. One exception for clippy: a rule
  with `max_nesting` shares the pass of the other clippy rules, under the three conditions of SPEC-scripted-checks,
  WO-engines-clippy-one-pass (the same value in every sharer that sets it, no `excessive_nesting` sharer without
  it, and no clippy.toml of the repository's own).
- Proof (note 16, 1.17): a ZIT runs the same rule file grouped and one rule at a time on files the test made, for
  each engine installed, and the findings per rule are equal.
- Savings (SPEC-savings): a shared run is one counted run; its characters count once, and each rule in the group
  shows its share in `counted` as the lane finds plainest (whole run on the first rule, 0 on the rest is acceptable).
  As built: the characters go on the first
  rule the run settles whose severity is not watch; every other rule of the group has no count, a run whose settled
  rules are all watch counts on none, and each rerun after an unknown check counts the same way over the rules it
  settles. Why: SPEC-savings K leaves a watch rule's run out of the count, so a count on a watch rule first in a
  group would drop the whole run.

## Links in what cctao reads from the repository (ADR 0098)
A repository may hold links that point anywhere. Each read engines makes of a repository file is one of two kinds,
and the kind decides whether it follows a link.
- **A file cctao reads for itself is read without following a link.** cctao uses its content for its own purpose,
  and no engine reads it as that file. Examples: the first line of an extensionless script ("ShellCheck's files",
  below), and an ast-grep rule's YAML (SPEC-engines, ast-grep check path). Such a read goes through
  `Files::read_no_follow` or an open that follows no link. A link there is left out or Failed, as each line says. A
  read that is Failed for a link names the setting that lifts it (ADR 0146): today only ast-grep's rule YAML is
  Failed this way. A link left out is not a refusal and has no setting (SPEC-cli, Each refusal cctao imposes has its
  own override).
- **A file cctao reads because an engine will read it is read as that engine reads it.** That is an engine's
  settings, which cctao vets, merges or looks for:
  - vets: gitleaks' config chain and `.gitleaksignore`;
  - merges: ruff's project settings and extend chain (ADR 0091);
  - looks for: the config names an adapter checks to tell whether the engine has a config, or where its project
    is.

  cctao follows a link there exactly where the engine follows one (ADR 0089). Refusing it would vet or merge
  something other than what the engine reads; following where the engine does not would vet the wrong file.
- **ast-grep's sgconfig is the one stricter read** (ADR 0104). ast-grep reads it, but cctao reads it following no link, and only
  as a regular file with a single hard link (`Files::read_single_link`). A link, a hard-linked file or anything else
  there refuses every ast-grep rule, as an sgconfig cctao cannot read (SPEC-engines, "ast-grep loads no native code
  from the repository"). The refusal runs nothing, so no rule reads clean over a file cctao did not vet.
- A read that fits neither is a design question for the designer before it is built.
- On Windows a link is what each line already says: a symbolic link or a junction, unless the line names every
  reparse point.

## Code a repository names runs when it is checked (ADR 0106)
cctao runs each engine as you would run it yourself, so checking a repository runs code that repository names,
through the engines below. cctao is not a sandbox: a check gives a repository's code the same trust as building it.
- **The engines that run it**, and how:
  - clippy: `cargo clippy` compiles the workspace, so build scripts and proc macros run, and `.cargo/config.toml`
    can name a rustc wrapper, a runner and environment.
  - cargo-metadata: cargo reads `.cargo/config.toml`.
  - Periphery: builds the Swift package, so `Package.swift` and the build-tool plugins it declares run.
  - swift-package: evaluates each `Package.swift`.
  - ESLint: the repository's own `node_modules/.bin/eslint` where there is one, its JavaScript config, and the
    plugins that config loads.
  - stylelint: its JavaScript configs, plugins and custom syntaxes.
  - mypy: the plugins its config names.
  - pylint: `load-plugins` and `init-hook`.
  - RuboCop: `require` in `.rubocop.yml`.
  - PHPStan: `bootstrapFiles`, extensions and services in its config.
  - golangci-lint: the Go build of the packages it checks, cgo included.
  - sqlfluff: the templater its config picks.
  - clang-tidy: flags in the compile database, which can load a compiler plugin.
  - dart: analyzer plugins its `analysis_options.yaml` names.
  - git, through ccvcslib: programs the repository's git config names, such as `core.fsmonitor`.
- **The engines whose config could load code, and that cctao stops:** ast-grep (SPEC-engines, ADR 0093),
  markdownlint-cli2 (its JavaScript configs and options files are refused), RuboCop's `.rubocop` options file
  (refused), Vale (only `StylesPath` and `Vocab` are kept), ShellCheck (`--norc`), and vulture and Periphery (each
  given an empty config).
- An engine added later that runs code a repository names is added to the first list in the same change, before it
  is built.

## No silencer is honoured unseen (ADR 0107)
The rule file is the only home for an exception, and every report counts the exceptions in force. Many engines have
ways of their own to silence a finding or leave out files: a setting in their config, an ignore file, a comment in
the code. cctao handles each such way in the first of these that applies:
1. **Turned off.** cctao passes a switch, or a value that overrides the setting, so it does nothing for the run.
2. **Refused.** Nothing turns it off, and it is in a file cctao can read before the run. A rule the setting touches
   is Failed before its findings are read, with a why naming the file and the setting. This is how mypy's
   `ignore_errors`, dart's `exclude`, RuboCop's todo file and gitleaks' allowlists are handled.
3. **Stated.** Nothing turns it off, and cctao cannot see it before the run: a comment in the code. The same holds
   where cctao reads the setting but cannot tell from what the repository holds that it touches the rule (a
   SwiftLint alias, below; ADR 0125). The engine's section in ENGINES.md states it as something cctao cannot turn
   off. Where the baseline sets have a rule that
   reports such comments, that rule is how the rule file sees them.

Ruff's project silencers are the one other case: they are merged and counted (SPEC-engine-settings). Before an engine
order picks 2 or 3, it checks the engine for a switch that would make it 1, and names that check in the order.

**A config cctao cannot read fails the rule** (ADRs 0129 and 0131). This covers any config file the engine would read
for the rule that cctao reads, inside the repository or outside it (a user or system config such as
`~/.gitconfig`). It does not matter whether cctao reads the file for its silencers, its settings or its reads list.
When such a file is there but cctao cannot read it as text, the rule is Failed, and the run's findings are not
reported:
- a file cctao reads before the run fails the rule before the engine runs;
- a file cctao reads only for the reads list, which is made after the run from the files the run checked, fails it
  when that list is made, in place of the run's outcome. A rule that ran nothing, or is not available, makes no
  reads list;
- "cannot read it as text" means a read error, such as permission denied, or bytes that are not UTF-8;
- the why names the file and the error;
- the file is never treated as absent, since the engine may read what cctao cannot, and a silencer would then be
  honoured unseen.

"There" means what the engine would read:
- a file, or a link to one;
- a name whose look fails for a reason other than nothing being there (ADR 0111);
- for dart, a file an `analysis_options.yaml` names as an `include` that is anything else but a folder, such as a
  pipe, a socket or a device, or a link to one (ADR 0134). The why names the file and `not a regular file`, as the
  `.gitleaksignore` line in SPEC-engines does.

Nothing being there is not refused. A folder or a dangling link at the name is treated as the engine treats it,
except at ast-grep's sgconfig, which cctao reads only as a regular file with a single hard link (above; ADR 0104).
The gitleaks lines in SPEC-engines (the extend chain and `.gitleaksignore`) and SwiftLint's nested configs were this
line's first cases.

**A failed look at a root file fails the rule** (ADR 0132). Some engines take their root as the nearest folder, at
or above the rule's folder, that holds a certain file: `Cargo.toml` (clippy), `pubspec.yaml` (Dart) and
`Package.swift` (Periphery). cctao looks for that file in each folder in turn:
- where the look answers that a file is there, that folder is the root;
- where it answers that no file is there (not found, not a folder, or something other than a file at the name),
  cctao goes on to the parent;
- where it fails for any other reason, such as permission denied or an I/O error, the rule is Failed before the
  engine runs. The why names the file and the error. cctao never goes on to the parent, since it cannot tell which
  root the engine would use, and a parent root would check another project.

This line does not cover a file looked for apart from the root. A failed look at `clippy.toml` or `.clippy.toml` is
a case where Tao cannot tell, so the `max_nesting` rule runs alone (SPEC-scripted-checks, the shared clippy pass).

**The settings honoured unseen when this rule was written.** Each takes the first of 1 to 3 that applies:
- golangci-lint: `exclusions`, `issues.exclude`, `issues.exclude-rules`, `issues.exclude-use-default`,
  `exclude-rules`, `run.skip-dirs` and `run.skip-files` in the config it reads. Also the settings under
  `linters.settings.<linter>` that leave out files or findings, for the linter a rule checks. No run flag reaches
  them, so each is refused (2) by this line (ADR 0115):
  - **The line is the linter's own default.** A written value is refused when it leaves out files or findings that
    the default would report. A value equal to the default is not refused. A default that already leaves something
    out is the check as the linter defines it, and ENGINES.md states it.
  - **An enum or level setting** (a confidence, a severity, a scope, a mode) is refused only at the values that leave
    findings out.
  - **A selection list that replaces the linter's default set** of checks is refused; one that only adds to it is not.
    In a setting that holds both, only the keys that leave out are refused.
  - **A policy the check enforces is not a silencer:** an allow or deny list such as depguard's rules or gomodguard's
    allowed modules says what the check reports, as a rule's YAML does for ast-grep.
  - **What a key does is read from golangci-lint's schema,** from its description, not from the key's name. The
    default is what the tested golangci-lint does with the key unset: read from the schema, else from the linter's
    documentation, and where a real run of that version shows otherwise, the run wins (ADR 0119).
  - **A key cctao cannot classify is refused,** because cctao cannot tell what it leaves out (ADR 0117). That covers
    a key the schema does not describe, and a key whose effect depends on other keys in a way cctao does not judge,
    such as revive's `rules` list. It also covers a text or pattern whose effect depends on the code it is matched
    against, such as gosec's `#nosec` tag, testpackage's `skip-regexp` and wrapcheck's signature and pattern lists:
    any value other than the default is refused, since code written later may match it (ADR 0121).
  - **An empty list** is read as the linter reads it: where the linter takes it as its default, it is the default and
    is not refused; where it takes it as no checks, it leaves out every check and is refused.

  The keys, classified from the schema of the tested golangci-lint, are listed in ENGINES.md.
- pylint: `ignore`, `ignore-paths` and `ignore-patterns` in the config it finds, where pylint applies them to the
  files it is given.
- SwiftLint: `disabled_rules` and `only_rules` that leave out the check, and `excluded` and `included` that leave
  out a file the rule covers, in a `.swiftlint.yml` that applies. `excluded` and `included` are turned off: the run
  names every Swift file the rule covers, as git lists them, and passes no `--force-exclude`, so SwiftLint 0.65.1
  lints each named file whatever they say. A folder whose files git cannot list fails the rule (ADR 0071). The run
  is never batched and takes the command-line limit of SPEC-engines' batching bullet (ADR 0112). When the rule
  covers no Swift file, SwiftLint is not run: the rule gets SPEC-baseline's no-file outcome, with the why "no file
  its engine checks" (ADR 0122). A `.swiftlint.yml` in a subfolder holding a covered file whose `disabled_rules`
  names the check by its identifier is refused. One that names the check by another name SwiftLint accepts for it
  (an older identifier of a renamed rule) is stated (3), for two reasons. cctao holds no list of SwiftLint's names,
  so it cannot refuse it. And `--config`, the one switch that would turn the subfolder file off, drops every setting
  in it, as RuboCop's line below refuses to do (ADR 0125). So that the run is never read as clean there, each such
  subfolder file whose `disabled_rules` names any rule other than the check's identifier is listed under the report's
  `uncertain` (SPEC-report WO-report-1; ADR 0137). A refused subfolder file fails the rule and gives no entry, and an
  entry never reads as passed (SPEC-report; ADR 0140). Reading SwiftLint's own names at run time, which would close
  the gap, is not built.
- clippy: an `allow` for the check in `Cargo.toml`'s `[lints]` (1 or 2), and `#[allow]` or `#![allow]` for it in
  the code (1 or 3).
- RuboCop: a `.rubocop.yml` in a subfolder that applies to a file the rule covers. Its todo file and its `Exclude`s
  are refused, as the rule folder's are. The subfolder config is not dropped with `--config`: that would turn off
  every setting in it, not only the silencers.
- ast-grep: `.ignore` and `.gitignore` files beyond what git ignores, and `ast-grep-ignore` comments.
- markdownlint-cli2: `.markdownlintignore`, where it applies to the files cctao hands over.
- git diffs and `.gitattributes` (ADR 0109). Every diff cctao uses comes from ccvcslib (`added_lines` and `changes`,
  for `--base` and for the git engine's change checks). They pass `--no-ext-diff` and `--no-textconv`, so no
  external driver or textconv runs. What is left is an attribute that marks a text file `-diff`, `binary` or
  `diff=<driver>`: git then gives the file no added lines. It is stated, in SPEC-report, because ccvcslib takes no
  option for it and cctao reaches git only through ccvcslib (SPEC-layers). Each changed file it may touch is listed
  under the report's `uncertain` (SPEC-report WO-report-1; ADR 0137). It is turned off once ccvcslib passes
  git's attribute source set to an empty tree (`--attr-source=<empty tree>` or `GIT_ATTR_SOURCE`). That leaves
  every attribute unspecified, while git's own check still treats a real binary file as binary. `--text` is not
  the switch: it turns real binary files into text diffs.
- Comments, 1 or 3: ruff's `# noqa`, ShellCheck's `# shellcheck disable=` (in scripts and in actionlint and hadolint
  runs), clang-tidy's `NOLINT`, golangci-lint's `//nolint`, pylint's `# pylint: disable=`, SwiftLint's
  `// swiftlint:disable`.

A setting engines could not classify there is classified in its order by the same rule. `.cargo/config.toml` for
cargo-metadata silences no finding, so it is in the list above and not here.

## The adapters (one work order each, engines; named WO-engines-<engine>)
Each order: the entry, its reader (SARIF where the engine prints it), and tests: ZUT on the engine's real output saved
as a fixture; a ZIT running the real engine on a file the test made (a known violation found with its rule, place and
fix text; a clean file passes) that is NotAvailable, not skipped, where the engine is absent; and one Done 9 case in
cli's validation (WO-cli-done9, below). The order also lists the standard-set rules for its language (SPEC-baseline,
WO-baseline-sets) where note 17 names them.
- Wave 1: WO-engines-golangci-lint (JSON; it runs Staticcheck), WO-engines-pylint (JSON), WO-engines-clang-tidy (its
  text diagnostics; needs a compile database or flags from config, else NotAvailable with that why),
  WO-engines-shellcheck (its JSON). No WO-engines-oclint (OCLint is dropped, above).
  - **ShellCheck's files:** cctao lists them from the tracked files in the rule's scope (git ls-files, through
    ccvcslib's `tracked_entries` since engines-ccvcslib, develop ec9844e; procio before): those ending `.sh`,
    `.bash`, `.ksh` or `.dash`, and those with
    no extension whose first line is a shell shebang, `#!` then a path whose last part is `sh`, `bash`, `dash` or
    `ksh`, or `env` followed by one of them (`#!/usr/bin/env bash`). Only the first line is read, at most 256 bytes,
    of a regular file opened without following a symlink; a file that cannot be read is left out, not Failed. A hook
    or a `bin/` script is the common case, and leaving it out would let it read clean. Other shells (`zsh`, `fish`)
    are not ShellCheck's and are left out, a file with a shell extension included: a `.sh` whose first line is a
    shebang naming anything but `sh`, `bash`, `dash` or `ksh` (`#!/bin/zsh`, `#!/usr/bin/env fish`,
    `#!/usr/bin/env python3`) is left out too (creator #7661, item 2; ShellCheck answers it only with SC1071).
    No such file in scope: SPEC-baseline's "no file the engine checks".
    A file git marks skip-worktree is not handed over, even on disk: the list is git's index (ccvcslib's tracked
    entries kept only `CheckedOut`). ENGINES.md states it as a limit. On a narrowed run, a skip-worktree or missing
    file under the paths with a shell extension goes in `skipped` instead of going unmentioned (SPEC-engines, A
    tracked file under the paths that is not in the working tree; ADR 0150); one with no extension cannot be judged
    without its first line and gives no entry.
    **Untracked files count too:** the list adds the untracked files git does not ignore (ccvcslib's
    `untracked_entries`, asked at the repository top), so a new script is checked before it is committed, as ruff and
    SwiftLint see it. **No symlink is handed over:** a path that is a symlink, with an extension or without, is
    left out, as ast-grep's YAML is never read through one; its target, where it is a file in scope, is listed itself.
    A script with merge-conflict markers is listed like any other; ShellCheck cannot parse it, so it is skipped
    (below), and it never reads clean (engines-shellcheck-list). On Windows the shebang is read as on Unix, with the
    file opened following no link (a symbolic link or a junction; another kind of reparse point, such as a OneDrive
    file, is read; ADR 0021), so an extensionless script is checked there too.
  - **A script ShellCheck cannot parse is skipped** (Bob, 2026-12-11, through creator #7701: "a script ShellCheck
    cannot parse is reported as skipped with its file and reason, and the rest of the rule's files are checked; it
    never fails the whole rule"; ADR 0042; built after the stop lifts). A file is unparsed when ShellCheck's JSON
    gives it an error-level comment from its parser: SC1071 (a shell it does not support) and the parse errors
    (SC1072, SC1073 and the others the engines lead finds at ShellCheck's tested line, listed in ENGINES.md). Its
    other comments are dropped, since ShellCheck did not read it through. The rule keeps every other file's
    findings, and the file goes in the report's `skipped` list (SPEC-report) with its path and, as the why, the
    parser's code and message: `SC<code> <message>`, the code being what a reader looks up. The rule's outcome is what the other files make it; a rule whose every file is skipped is Failed,
    since nothing was checked. That holds for files ShellCheck was given; a narrowed rule whose only files under the
    paths are not in the working tree never runs and is not applicable (SPEC-engines; ADR 0150).
- Wave 2: WO-engines-vulture (its text lines), WO-engines-periphery (its JSON; it builds the project, so NotAvailable
  without a project it can build).
- Wave 3: WO-engines-gitleaks (SARIF; `kind = "security"` rules; a finding's `what` never carries the secret
  itself), WO-engines-cargo-audit (`--no-fetch`, JSON; path Cargo.lock, no line; NotAvailable when the local database
  is missing, with the command that fetches it in the why).
- Wave 4: WO-engines-eslint (the repository's own ESLint and config, found on PATH or in the rule file's folder's
  node_modules/.bin; JSON), WO-engines-mypy (JSON), WO-engines-pmd (SARIF), WO-engines-detekt (SARIF),
  WO-engines-rubocop (JSON), WO-engines-phpstan (JSON), WO-engines-dart (the analyzer's machine format).
  - **Which ESLint** (engines-eslint-local-bin):
    `<rule file's folder>/node_modules/.bin/eslint` first, PATH as the fallback, and that one program answers
    availability, the version probe and the run, run by its absolute path. It is the repository's own ESLint, beside
    the plugins its config loads (as npx picks it); this adds no trust: cctao already runs the repository's config
    and plugins as installed (ESLint's plugins, below). markdownlint-cli2 and stylelint stay PATH-only. Built in
    engines-eslint-local-bin (develop ec9844e): one `program_for` serves availability, the version probe and the run;
    `node` is in the `needs` of ESLint, stylelint and markdownlint-cli2 and is looked up on PATH, so a missing node is
    NotOnPath naming node (cause EngineNotOnPath), never clean. SECURITY.md states the trust. `cctao rules` and the
    report's engines line ask `availability_in` for the rule file's folder too (develop 0f82d5f), so a local-only
    ESLint is available in all three.
  - **ESLint's plugins:** cctao sets no NODE_PATH or module path; the repository's config resolves
    its plugins as the repository installed them. A config that does not load is Failed with ESLint's message; a
    check the loaded config does not define is NotAvailable.
  - **PHPStan's check is a level:** `0` to `10` or `max`, passed as
    `--level`; the rule reports every finding at that level, narrowed by its paths and exceptions. A numeric level
    the installed PHPStan refuses is NotAvailable (too old); a check neither digits nor `max` is Failed (malformed).
    Not an error identifier: PHPStan cannot list or validate them, so a misspelled one would read clean.
  - **Dart needs a pubspec.yaml:** none at or above the rule's folder, up to the git top, is NotAvailable
    with a why naming it, as Periphery's no-Package.swift case is.
- Wave 5: WO-engines-markdownlint (markdownlint-cli2, JSON), WO-engines-yamllint (parsable), WO-engines-actionlint
  (JSON), WO-engines-hadolint (SARIF), WO-engines-vale (JSON), WO-engines-stylelint (JSON), WO-engines-sqlfluff (JSON).
  - **Vale:** a check is a Vale rule name (`Style.Rule`). No .vale.ini at or above the
    rule's folder, up to the git top, is NotAvailable with a why naming it; a `config` named on the rule stands in for
    it, with the same checks (outside the git top is NotAvailable). A check whose style no `BasedOnStyles` in that
    config names is NotAvailable; a config Vale cannot load is Failed with Vale's message.
  - **Vale's wrapper:** cctao runs Vale with its own ini, written in a temp folder and removed after the run, never
    in the repository; it fetches no style. The ini carries the repository's `StylesPath` (absolute),
    `MinAlertLevel = suggestion`, its `Vocab`, and one `[*]` section with `BasedOnStyles = <the check's style>`. cctao
    passes the rule's git-listed files in formats Vale reads, taken from a real run
    (`is_vale_source`), so the rule file decides scope; with none, the rule is NoFiles before availability. None of the repository's skip keys reaches Vale (`BlockIgnores`, `TokenIgnores`, `IgnoredScopes`,
    `SkippedScopes`, `IgnoredClasses`, a section's `Style.Rule = NO`), global or per section: all are off, nothing is
    refused. Inline `<!-- vale off -->` stays on. `Vocab` stays on as a stated limit: it
    defines what a correct word is, not a finding let through at a place.
  - **stylelint and markdownlint-cli2:** as ESLint, cctao sets no module path; they run from PATH.

## WO-cli-done9 (cli, validation)
- One Done 9 check per adapter as it lands, in make accept: a rule naming the engine reports a known violation in a
  file the test made, with its rule, place and fix text; with the engine absent (PATH without it) the rule reports
  "not available". The accept report lists each engine's version.
- Proven in make accept: golangci-lint 2.15.0, pylint 4.1.4, clang-tidy 23.1.6, vulture 2.16, Periphery
  3.8.0, gitleaks 8.30.1 and cargo-audit 0.23.0, each case PASS on develop 88d59a4
  (32 PASS, 0 FAIL, 0 NOT RUN). Then waves 4 and
  5, ShellCheck and git (cli-done9-wave45, develop 2cf582e; cli-done9-shellcheck-git, develop f957798): ESLint
  10.15.0, mypy 2.4.1, PMD 7.29.0, detekt 1.23.8, RuboCop 1.92.3, PHPStan 2.3.7, dart 3.14.1, markdownlint-cli2
  0.24.2 (markdownlint 0.42.2), yamllint 1.38.0, actionlint 1.7.12, hadolint 2.15.1, Vale 3.28.1, stylelint 18.1.0,
  sqlfluff 4.5.0, ShellCheck 0.11.0 and git 2.56.0, each Done 9 case PASS in make accept on develop f957798
  (jj-integration/target/accept-report.md: test run exit 0, 64 PASS; all 23 Done 9 engines).

## Installs (creator, on this Mac; one request through Orc)
- Make accept needs each engine installed. Homebrew or the language's own installer, per wave, before that wave's
  Done 9 checks run: golangci-lint, pylint, llvm (clang-tidy); vulture, periphery; gitleaks, cargo-audit;
  eslint with typescript-eslint, mypy, pmd, detekt, rubocop, phpstan, dart; markdownlint-cli2, yamllint,
  actionlint, hadolint, vale, stylelint, sqlfluff. ShellCheck is already installed.

## Docs (orc; the designer drafts after each wave lands)
- docs/reference/ENGINES.md gains each entry: name, program, how check picks a rule, params, where it is not available.
