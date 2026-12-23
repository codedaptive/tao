# Changelog

All notable changes to Code Chi Tao (called Temperare in versions up to 0.4.0) are recorded here, newest first.
Versions are `MAJOR.MINOR.PATCH`. Before 1.0 a minor version may change what a rule file or the `--json` output
means; each entry says so under "Changed". Each version is the git tag `v<version>`.

## 1.2.0 — not yet released

**A `ripgrep` engine, a warn-only set for hardcoded paths, and the comment rules warn instead of refusing.** MIT
licensed.

### Added

- The `ripgrep` engine: a rule names a pattern (Rust's `regex` syntax) and each matching line in the rule's files is
  a finding. `rg` runs with `--no-config`, so a ripgrep rule that carries `config` is refused. Its runs are not
  counted in the tokens saved.
- Baseline set `paths@1`: eight `ast-grep` rules, `tm-paths-hardcoded-<language>` for Rust, Swift, Python,
  JavaScript, TypeScript, Go, C and C++, warn on a string literal a change adds that holds a home path
  (`/Users/<name>/...`, `/home/<name>/...`), `~/devlop/...` or `codeteam-jj`. They run only with `--base`; test
  folders are left out.
- Baseline sets `standard@4` and `comments@3`: `standard@3` and `comments@2` with the ten comment rules at severity
  `warning`, so a comment a change adds is counted and never fails the check. `standard@3` and `comments@2` are
  unchanged.
- Optional rule keys `library` (the library to use instead) and `sample` (a repository path or a URL showing it
  used), on any rule and on a set rule through `[[override]]`. The text report prints `use: <library>[; see
  <sample>]` or `see: <sample>` after the fix, `--json` carries both (null when unset), and `--loosened` never lists
  them.

### Changed

- `line_refs` reads with `rg`: git lists the files, `rg` searches them and counts the named files' lines. Where a
  ripgrep rule would be not available, `line_refs` is too.
- When git cannot list the rule file's folder inside a repository (a broken worktree `.git`, git failing to start or
  stopping), each rule that needs the listing fails with git's error and the check exits 5.
- A rule whose `exclude`, or one of whose `outside_kits`, covers every path (`**` or `**/*`) is not applicable (a
  baseline rule) or covers nothing (a rule of the repository's own) before any listing, and its engine never runs.
- With `--base`, neither side of the comparison follows a link: a symbolic link, a folder or a path under a link
  reads as empty at the base as at the head, so an unchanged link's finding is no longer reported as new.
- With `--base`, the copy made at the base commit links what sits beside the repository's top, so a dependency named
  relative to it (`path = "../lib"`) resolves in the copy as it does at head.
- A version printed as `v1.7.12` (as `go install` builds print it) is read as 1.7.12 and checked against the tested
  lines.
- When `cctao` cannot write its report or other output to stdout, it says so on stderr and exits 2, for every
  command.
- `cctao --version` prints 1.2.0.

## 1.1.2 — 2026-12-22

**`cctao --version` names the installed build.** MIT licensed.

### Changed

- `cctao --version` prints the workspace version (`cctao 1.1.2 (<commit>)`), so a check of an installed tree finds the
  version it expects.
- New embedded rule sets `standard@3` and `comments@2` accept the test-level line (`// codechi:test <level>` or
  `# codechi:test <level>`) on line 1 in the eight rules that refuse a change adding a comment. `standard@2` and
  `comments@1` are unchanged; a repository takes the new sets by moving one line of its rule file.
- The `git` engine gains the checks `change_adds` and `line_refs`, and the `ast-grep` engine gains a resolve mode.

## 1.1.1 — 2026-12-12

**The older-engine warning and the skipped files now reach the report.** MIT licensed.

### Changed

- `cctao check`, `cctao rules` and `cctao baseline test` print a warning for an engine at an older or unreadable
  version; the engines entry in the report is marked tested only for a listed line.
- Files an engine skipped (for example scripts ShellCheck cannot parse) reach the report as skipped lines and in the
  `skipped` list of the JSON output.
- `cctao rules` shows each rule's own availability.
- The savings count holds the files each engine run reads, and the not-read line for ruff comes from the completed run.
- The documents (`ENGINES.md`, `OUTPUT.md`, `COMMANDS.md`, README) describe what 1.1.0 and 1.1.1 do: older engines run
  with a warning, the flags and features each engine needs, refused configuration, narrowed checks, ShellCheck,
  shared markdownlint runs and the savings classes.

## 1.1.0 — 2026-12-12

**The comment rules as a set of their own, and engines that run at an older version.** MIT licensed.

### Added

- Baseline set `comments@1`: the ten rules that report a comment a change adds, alone. `standard@2` carries the same
  ten.
- ShellCheck leaves out files with a shell extension whose first line names zsh, fish or another interpreter, and skips
  a script it cannot parse instead of failing the rule.

### Changed

- An engine at an older or unreadable version now runs. A rule is not available only when it needs a flag or feature
  that version lacks.
- A rule for one of the eleven engines that take no configuration is refused when it carries any.
- A narrowed check hands each engine only its own files.
- Markdownlint rules with the same configuration share one run.
- The savings count in `cctao stats` is worked out per engine class, counting only the records that answer a rule of the
  run.
- An error reading ruff's settings is named.

## 1.0.0 — 2026-12-11

**First stable release.** MIT licensed.

### Added

- `--help` and `-h` on every command print that command's usage.
- The report has a `skipped` list (empty until engines report what they skipped), and the text report prints it.
- Release archives carry SLSA build provenance (an `.intoto.jsonl` file beside the archives), in addition to the
  minisign-signed `checksums.txt`.
- `install.sh` fetches a pinned minisign 0.12, checked against its sha256, when none is installed.

### Changed

- The line naming ruff settings files that no ruff run reads now takes the files ruff was actually given from the
  engine itself, and is not printed when the check did not complete.
- `cctao install` offers Grok Build instead of Cursor; `--target cursor` is a usage error.
- `--base` with a rule file that is in no git repository exits 2.
- Tao's own `tao.toml` uses `standard@2`.
- Documents name Grok Build.

## 0.7.5 — 2026-12-11

**A second baseline set, `standard@2`, which also reports comments a change adds, and a way to bring a project's ruff
settings into the rule file.** MIT licensed.

### Added

- Baseline set `standard@2`: the 53 rules of `standard@1`, unchanged and in their order, then ten that report a comment
  a change adds (`tm-change-adds-comment-<language>` for Rust, Swift, Python, JavaScript, TypeScript, Go, C and C++,
  and `tm-change-adds-doc-comment-rust` and `-swift`), each at severity `error`. They run only with `--base` and look
  only at what the change adds, so a comment already in a file is never reported. `standard@1` is unchanged.
- `cctao import ruff [--rules] [--dry-run | --restore]` turns the project's ruff settings into ruff rules with `ignore`
  and `per_file_ignores` params and keeps the other settings in `tao-ruff.toml`. `--restore` puts everything back
  exactly, and `cctao uninstall` restores open imports first. It refuses, changing nothing, when another ruff settings
  file sits where the search would reach.
- The top-level rule-file key `settings_win` (`project` by default, or `tao`) says which ruff settings win when
  the project's own and the rule's disagree. A ruff rule may carry `ignore` and `per_file_ignores` params.
  `cctao rules --loosened` lists a change of `settings_win`, and a changed project ruff settings file, as loosened.
- `cctao rules` marks a ruff rule that takes the project's ruff settings with "(from the project's ruff settings)".

### Changed

- ruff runs once per settings file, merged with the project's own settings as `settings_win` says; the report counts
  what those settings silenced. The ruff section of `docs/reference/ENGINES.md` has the arguments of each run.
- The counts line says "1 finding", "1 error", "1 warning" and "1 exception" at exactly one, and plural otherwise,
  zero included.
- The help text names the local findings log: on by default, off with `cctao state off`.
- `serde_json` is updated, closing RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659; `cargo audit` is clean.

## 0.7.4 — 2026-12-10

**An engine newer than the versions `cctao` was tested with now runs, with a warning, instead of stopping the check.**
MIT licensed.

### Added

- An engine at a version above its newest tested line runs. `cctao check`, `cctao baseline test` and `cctao rules`
  print one warning per such engine on stderr, `cctao: warning: <engine> <version> is newer than cctao <version> was
  tested with (<lines>); its findings may differ`. The report's engines entry carries `"tested": false` and the text
  shows ` (untested)` after the version. The warning never changes the exit code. An older version, a version between
  two lines and one `cctao` cannot read are still "not available" (exit 3).
- `cctao stats [--since <period>] [--json]` sums the tokens saved from the savings log, per repository and in total.
- `CCTAO_SESSION` names the session whose engine runs are counted once.
- `CCTAO_TOKENS_SAVED=1` prints the tokens-saved line; `CCTAO_TOKENS_SAVED=0` keeps it off.
- A rule file may write `engine = "ting"` for the engine written `engine = "tessera"`; both are read the same.

### Changed

- An engine newer than every version `cctao` was tested with used to make its rules "not available" (exit 3); it now
  runs, with the warning above.
- The tokens-saved line is off by default. `CCTAO_TOKENS_SAVED=1`, or `savings_line = true` in
  `~/.config/cctao/config.toml`, turns it on. The line is a plain
  statement with no request to the agent. `--json` always carries the estimate as `saved`.
- With no session, every engine run counts and the savings log line carries `"session":null`; before, nothing counted.
- Exit 3's next step for a rule that names the graph engine says the checks are not available yet.
- The README gains a first run, what `cctao` needs and touches, and the tested-versions policy; the new
  `docs/reference/COMMANDS.md` and `STATE.md` list the commands and the local files.

## 0.7.3 — 2026-12-09

**The first release with built packages: a curl installer, Homebrew, and a Windows installer.** MIT licensed.

### Fixed

- `install.sh` on macOS checks the notarized binary with `spctl --assess --type open --context
  context:primary-signature`; the earlier `--type execute` check refused every command-line binary, so the install
  stopped at "Gatekeeper assessment failed".
- `install.ps1` stops only a `cctao.exe` that runs from the install path.
- With `--base`, the copy of the repository that engines run at the base commit is made in a folder of its own, takes
  only `Cargo.lock` from the lock files, skips a listed entry that does not exist, and rewrites the paths in a
  compilation database (arguments, command and Windows MSVC flags) to the copy.
- The release workflow's macOS step says the binary declares a minimum of macOS 11.0.
- `docs/reference/ENGINES.md` says a head entry that does not exist is skipped on every OS.

## 0.7.2 — 2026-12-08

**This release has no built packages: the step that signs the checksums failed. Version 0.7.3 is the first with
packages.** MIT licensed.

### Added

- Every `v*` tag builds `cctao` for macOS (arm64 and x86_64), Linux (x86_64 and arm64) and Windows (x64 and
  arm64), and publishes the archives with a `checksums.txt` signed with minisign. The macOS and Windows binaries
  are signed (macOS also notarized) when the release's signing secrets are set; without them that step is skipped
  with a warning. The macOS binaries declare a minimum of macOS 11.0.
- `install.sh` (macOS and Linux) and `install.ps1` (Windows) install a release after checking its sha256 sum and the
  minisign signature, and remove it again with `--uninstall` and `-Uninstall`. `brew install
  codedaptive/codechi/cctao` installs the same archives through Homebrew.

## 0.7.1 — 2026-12-08

**The README's Install section leads with curl, Homebrew and Windows, then building from source.** This release has
no built packages: its package build did not complete on macOS. Version 0.7.2 is the first with packages. MIT
licensed.

### Added

- The release workflow, `install.sh` and `install.ps1`, which install from a release's built packages.
- The README's Code Chi table links the tools that have a public repository.

### Changed

- The acceptance report's version lines say why an engine's version could not be read.

## 0.7.0 — 2026-12-07

**`--base` reports what a change caused, an engine runs only at a version it was tested with, and the approvals
and the files `cctao` keeps can be checked.** Built from source; there are no release downloads yet. MIT licensed.

### Added

- `--base <rev>` now reports the findings the change caused: each rule that found something is run again on that
  commit with the same paths, and a finding it already had there is left out. The git engine's change rules and
  ast-grep count mode are not run on the base. A rule that fails or is not available on the base is failed, exit 5,
  with `on the base <commit id>: <why>`. `--added-lines` keeps the earlier meaning: only findings on lines added since
  the commit, with nothing run on the base.
- With paths given, each engine that can be given them runs on those paths alone, and its findings are the ones the
  whole run would give, cut to the paths. A rule with no file under the paths is not applicable, with that said as
  the reason. Each engine's way of narrowing is in `docs/reference/ENGINES.md`.
- Each engine has tested version lines. `cctao` runs an engine only at a version inside one of them; an engine at
  another version, or one whose version cannot be read, makes its rules not available (exit 3), never clean. The
  acceptance report lists the tested line beside each engine's version.
- `cctao state` shows the folder `cctao` keeps its files in and what each file holds; `cctao state off` and
  `cctao state on` turn recording of the savings log, the telemetry file and the session keys off and on. Each log is
  bounded at 16 MiB and rotated to `<name>.1`; session key files older than 30 days are removed.
- `[approvals]` in the rule file (`by = "author"` or `by = "signature"`) makes `cctao check --base` and
  `cctao rules --loosened --base` check who approved each exception a change brings, against the commit that made
  it. The check's result is the `approvals:` line of the report. Without the table `approved` is text that is
  shown and not checked.
- The acceptance checks cover all of the above, and the whole suite passes on macOS.

### Changed

- A relative repository path an engine receives as an operand is given as `./<path>`, or after the engine's `--`,
  so a file or folder named like an option cannot be read as one.
- `cctao check` never reads the savings log or the telemetry file; only `cctao state` reads them.
- The workspace type-checks for Windows (`x86_64-pc-windows-msvc`) and Linux (`x86_64-unknown-linux-gnu`). Its
  tests are run on macOS only.

## 0.6.0 — 2026-12-01

**Three checks a linter cannot make: the direction of a workspace's layers, files that must change together, and
clippy's rules in one pass.** Built from source; there are no release downloads yet. MIT licensed.

### Added

- Two engines that check the layers of a workspace, `cargo-metadata` for Rust and `swift-package` for Swift, each
  with one check, `layers`: no package depends, by path, on a package in a higher layer. The rule's `params` give
  the layer folders, lowest first (`layers`), and may put a folder in another layer (`place`). Tao reads no manifest
  itself: the path dependencies come from `cargo metadata --no-deps --offline` and from
  `swift package dump-package`, so nothing is fetched and nothing is built. A finding is on the depending package's
  `Cargo.toml` or `Package.swift` and has no line. A `swift-package` rule runs each `Package.swift` it reads, as
  `swift build` does; see `SECURITY.md`.
- A second check for the `git` engine, `co_change`: a change that touches a file matching `changed` must also touch
  a file matching `with`, such as a public interface and its document. Like `test_ratio` it judges a change, so it
  needs `--base`. Deleted, renamed and binary files count as touched.
- `house@2` is proven with the other ready sets: in the acceptance record all 128 rules of `house@1`, `house@2` and
  `standard@1` hold on their own failing and passing cases.
- The acceptance checks cover the three new checks, each against the real program (cargo 1.95.0, Swift 6.4.2 and
  git 2.56.0).

### Changed

- **Tokens saved are counted only in a session.** The tokens-saved line, its log line and the counts in `saved`
  appear only when the environment variable `CODETEAM_SESSION` is set to a plain file name; without it there is no
  line and no log line, and `saved` carries every count as 0. Within a session an engine run counts once: run again
  on the same files it counts 0, and it counts again when a file it checked changes. The runs a session counted are
  kept in `~/.local/state/cctao/sessions/<CODETEAM_SESSION>.keys`, the one file a check reads back, and each line
  of the savings log gains a `session` field. A run of a `git`, `cargo-metadata` or `swift-package` rule is never
  counted. Programs that read the tokens-saved line or `saved` must set the variable to keep getting numbers.
- With `--base`, a finding that has no line is kept when its file has an added line, is untracked or was added
  since the base, and a `git` rule's finding is kept whatever its line. Findings that have a line are judged as
  before.
- A clippy rule with `max_nesting` joins the one `cargo clippy` pass the rule file's other clippy rules share,
  where it ran a pass of its own. It still runs alone when the repository has a `clippy.toml` of its own, when
  another rule of the pass sets a different threshold, or when a `clippy::excessive_nesting` rule of the pass sets
  none.
- A character with no glob meaning in a rule file's glob, such as `$`, matches itself. A glob that does not compile
  is a rule-file problem that names the rule, kit or override it is in.
- A release no longer waits for the Windows test run when the maintainers' Windows machine cannot be reached; the
  release record says whether that run was made.

## 0.5.0 — 2026-11-27

Built from source; there are no release downloads yet. MIT licensed.

### Changed

- The program is now Code Chi Tao ("Tao"). The binary is `cctao` (it was `tm`, with `temperare` as its long name), and
  the rule file is `tao.toml` (it was `temperare.toml`). `cctao` does not fall back to `temperare.toml`: rename the
  file. State lives under `~/.local/state/cctao` and `~/.config/cctao`, and `cctao install` and `cctao uninstall` place
  and remove the `cctao` binary and skill. Programs that read `--json` output or run `tm` must be changed to run `cctao`.
- Every git question goes through the ccvcslib library (v0.2.1); the crate that ran programs no longer holds a git
  module.
- `expires` is required on every exception in the rule file, as `reason` and `approved` already were; it was optional.

### Added

- A telemetry file: each `cctao check` that ends in a report appends one line to
  `~/.local/state/cctao/telemetry/<root>.jsonl`, where `<root>` is the id of the commit HEAD's first-parent line starts from. cctao never reads it back, no output names it, and `cctao uninstall` leaves it. The line
  and its fields are in `docs/reference/OUTPUT.md`.
- The `watch` severity: a `watch` rule runs, but nothing it finds is reported (the telemetry file alone holds it) and it
  never sets an exit code. The savings estimate leaves `watch` rules out.
- `house@2`, a second version of the house baseline set, with a rule that refuses a citation of a register number, a
  fact id or a "(name, date)" label in code comments. A rule file takes `house@1` or `house@2`, not both.

## 0.4.0 — 2026-11-22

Built from source; there are no release downloads yet. MIT licensed.

### Added

- Adapters for seven more engines, each proven by the acceptance checks against the real program: golangci-lint 2.15.0,
  pylint 4.1.4, clang-tidy 23.1.6, vulture 2.16, Periphery 3.8.0, gitleaks 8.30.1 and cargo-audit 0.23.0. Each is
  reported with its rule, place, fix and version, and is "not available" when its program is off `PATH`. Their limits
  are in `docs/reference/ENGINES.md`: vulture leaves git-ignored Python paths out of its scan, Periphery runs on Swift
  packages only and refuses anything it would fetch, gitleaks never prints a secret, and cargo-audit reads the local
  advisory database without fetching.
- Fourteen more engine names are accepted in a rule file: eslint, mypy, pmd, detekt, rubocop, phpstan, dart,
  markdownlint, yamllint, actionlint, hadolint, vale, stylelint and sqlfluff. They have no adapter yet, so a rule that
  names one is reported "not available" when it covers a file.
- `tm rules` lists the rules that do not apply (text, and `not_applicable` in `--json`), judged the way `tm check`
  judges them.

### Changed

- A finding's `line` is `null` in `--json` when the finding has none (cargo-audit's finding on `Cargo.lock`), where it
  was `0`; text output prints its path alone. A finding that has a line is unchanged. Programs that read `line` must
  accept `null`.
- `oclint` is no longer an engine name: a rule that names it is an unknown engine, like any other unknown name.
- A clang-tidy rule with no C-family source in its paths is judged to cover no file before the engine is looked up,
  as a ShellCheck rule with no script already was. A failed git listing stops only the judgement that needs the
  listing, not cargo-audit's check for a `Cargo.lock`.

## 0.3.0 — 2026-11-21

Built from source; there are no release downloads yet. MIT licensed.

### Added

- Baseline sets: `standard@1` (53 rules) and `house@1` (36 rules) are ready, and the acceptance record has all 89 rules
  holding. A rule file takes a set with `baseline = [...]`; `house@1` may be taken alone or with `standard@1`, and its
  five param rules are not applicable until an `[[override]]` gives the params. See `docs/reference/RULE_FILE.md`.
- `tm baseline test [--set <name@version>] [--json]` runs each rule of a built-in set on the failing and passing cases
  the set carries, each case in a throwaway git repository. With no `--set` it tests the ready sets. Exits 0, 1, 2 or 3;
  see `docs/reference/OUTPUT.md`.
- `tm rules --loosened --base <rev> [--rules <path>] [--json]` lists how the rule file was loosened since a commit:
  a rule gone, a severity lowered, paths narrowed, an exception added or its date moved later, a set dropped.
- Exit 6: a rule of the repository's own covers no file. The report lists it as `covers nothing` (`covers_nothing` in
  `--json`) and counts it.
- Exceptions take an optional `expires` day. An exception still covers on that day and silences nothing after it; the
  report lists the expired ones (`expired` in `--json`) and counts them.
- Adapters for ShellCheck and for git (`test_ratio`), and an ast-grep count mode for rules that compare against a base.
  Four engine names still have no adapter: golangci-lint, pylint, clang-tidy and oclint.
- `procio::git_cmd` is public, for programs that run git the way Temperare does.

### Changed

- `tm check` hands `--base` to the engines, so a rule that needs a base runs against it; with no base given it is
  listed as "not applicable".
- An engine's "not available" carries its cause, and `tm check` advises an install only for an engine whose own
  program is missing from `PATH`.
- A rule that covers no file runs no check; its engine is still looked up and asked its version, except for a
  ShellCheck rule with no script, which stops before any lookup.
- The fix for an unknown set names the sets as `name@version`, ready ones only for a rule file.
- `exceptions_in_force` counts only exceptions not expired.

## 0.2.0 — 2026-11-20

Built from source; there are no release downloads yet. MIT licensed.

### Added

- Tokens saved: a `tm check` that ran an engine opens its text with a `tokens saved` line, `--json` carries the
  numbers as `saved`, each such check appends one line to `~/.local/state/temperare/savings.jsonl`, and
  `savings_line = false` in `~/.config/temperare/config.toml` turns the line off. See `docs/reference/OUTPUT.md`.
- The report carries the day of the check (`date`), the findings each rule silenced (`silenced_by_rule`), the version
  of each engine that ran (`engines`) and the rules the check does not apply (`not_applicable`).
- Rules that would get the same answer from one run of their engine share that run, in a fixed order; see
  `docs/reference/ENGINES.md`.
- Threshold params, such as clippy's `max_nesting`.
- The rule file accepts eleven engine names. Six have no adapter yet and are reported "not available": golangci-lint,
  pylint, clang-tidy, oclint, shellcheck and git.

### Changed

- A `check` that clippy, SwiftLint or ruff does not know is reported "not available", naming the engine's version.
- A param that an engine does not take fails the rule.
- A rule that applies only with `--base` is listed as not applicable when no base was given.

## 0.1.0 — 2026-11-19

The first version. Built from source; there are no release downloads yet. MIT licensed.

### Commands

- `tm check [--rules <path>] [--base <rev>] [--kind quality|security] [--json] [<path>...]`: runs every rule's
  engine and prints the result, as text ending in a `next:` line or as one JSON object carrying `exit` and `next`.
- `tm rules [--rules <path>] [--json]`: reads and checks the rule file, lists each rule with its engine's
  availability, and lists the exceptions in force. It runs no engine.
- `temperare install` places the binary in `~/.local/bin`, links `tm` to it unless another program owns that name on
  `PATH`, and offers to wire a skill into Claude Code, Codex and Cursor. It records what it placed in
  `~/.local/state/temperare/installed`, and `temperare uninstall` removes what that record names.
- `tm help` and `tm --version`.

### The rule file

- `temperare.toml`, version 1: a top-level `owner`, kits (`[kits.<name>]` with `paths` and `owner`), rules
  (`[[rule]]`) and exceptions (`[[exception]]`).
- A rule has `id`, `engine`, `check` and `fix`, and may have `severity`, `kind`, `paths`, `exclude`, `kits`,
  `outside_kits`, `config` and `params`.
- An exception names one rule and one file, with a `reason`, who `approved` it, and an optional `what`.
- Every problem in a rule file is reported at once with its line, its column and what to write instead.

### Engines

- clippy (`cargo clippy`), for one lint the toolchain lists or for every warning, with an `allow` list. It needs
  `cargo-clippy` and `clippy-driver`.
- SwiftLint, for one rule identifier, with an optional config file.
- ruff, for a rule code, a code prefix, `ALL` or several joined by commas, with an optional config file.
- ast-grep, for a rule file of your own inside the rule file's folder, with named `params` filled into it.
- Tessera is accepted as an engine name. Its rules are always reported "not available".
- A `check` that cannot be matched back to findings fails its rule and never reads as clean: a clippy lint group,
  a lint the toolchain does not list or a `rustdoc::` lint; SwiftLint's `custom_rules`; a ruff rule name; an
  ast-grep rule file that is outside the rule file's folder, reached through a symlink to outside it, or
  hard-linked.
- A `check`, `config` or `params.allow` value that begins with `-` is a problem in the rule file, and each value
  reaches its engine joined to its flag, as that flag's value.

### The result

- One finding shape for every engine: rule, engine, kind, severity, owner, path, line, column, the engine's message
  and the rule's fix text.
- `--base <rev>` keeps only the findings on lines added since a commit, untracked files included.
- Exceptions silence the findings they cover; every result counts the silenced findings and the exceptions in
  force.
- Fixed exit codes for `tm check`: 0 nothing to refuse, 1 a quality error, 2 used wrongly or a rule-file problem,
  3 a rule not available, 4 security errors only, 5 a rule failed. `tm install` and `tm uninstall` exit 0, 1 when
  a step failed, or 2 when used wrongly.
- A failed rule's reason is printed in the text output and carried in `--json` as `stderr_tail`.
- Security rules (`kind = "security"`) carry an owner, and a security finding never makes the exit code 1.
  `--kind security` runs them alone.

### Known limits

- Rules with `engine = "tessera"` do not run.
- Exit code 1 does not say every rule ran: a run with a quality error ends with 1 even when another rule was not
  available or failed. The counts say so.
- A rule whose `paths` match no file reports nothing and is not flagged.
- A SwiftLint rule fails in a folder that holds no Swift file.
- The ast-grep rule file is opened without following symlinks on Unix only; elsewhere only its path is checked.
- Built and accepted on macOS. Linux and Windows are untested.
