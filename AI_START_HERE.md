# AI Start Here: Explain, Install and Use Code Chi Tao

You are an AI assistant meeting the Code Chi Tao (`cctao`) repository for the first time. Either a user said something like
"this looks useful, can you explain it and set it up?", or you are deciding whether this tool helps with the work
you are doing.

Use this document before improvising. Its path is the README's: a first run, what it needs and touches, get it, a
first success in five minutes, what to do when it fails, why try it, and how to contribute.

## Read in this order

1. **This file.** What Tao is, whether it helps, how to get it and run it safely.
2. **[`README.md`](README.md).** The same path for a person, with every output in full, the files `cctao` writes
   and the engine versions it runs. The tables of commands and flags are in
   [`docs/reference/COMMANDS.md`](docs/reference/COMMANDS.md).
3. **[`docs/reference/OUTPUT.md`](docs/reference/OUTPUT.md).** Read this before you parse anything: the JSON form
   field by field, and what each exit code does and does not tell you.
4. **[`docs/reference/RULE_FILE.md`](docs/reference/RULE_FILE.md).** Read this when you are asked to write or change
   rules.
5. **[`docs/reference/ENGINES.md`](docs/reference/ENGINES.md).** Read this when a rule is "not available" or
   "failed", or an engine does not do what you expect. It lists the version of each engine `cctao` runs.
6. **[`docs/reference/STATE.md`](docs/reference/STATE.md).** What `cctao` keeps on the user's disk, and how to
   turn it off.
7. **[`SECURITY.md`](SECURITY.md).** Read this before you run Tao on a repository the user does not trust.
8. **[`CONTRIBUTING.md`](CONTRIBUTING.md).** Only when you are changing Tao itself.

[`llms.txt`](llms.txt) is the compact index of the same set.

## Plain explanation

Use this when the user asks what Tao is:

Tao checks code against the rules a repository has chosen, and reports what it finds. The rules
live in one file, `tao.toml`. Each rule names an engine that does the checking (clippy for Rust, SwiftLint
for Swift, ruff for Python, ESLint for JavaScript, ast-grep for house rules about the shape of code, and 24 others),
where the rule applies, and the fix to show when it is broken. Tao runs those engines as programs, gathers what
they find into one report, and sets an exit code. It never edits the code.

The short version:

- One rule file per repository, exceptions included.
- One command, `cctao check`, and one report in one shape whichever engine found the problem.
- Every finding comes with the fix the rule's author wrote.
- Text for a person, `--json` for a program, a fixed exit code, and a last line that says what to do next.
- A rule that cannot be checked is reported "not available" or "failed", never clean.

## Does it help?

| The need | Answer |
|---|---|
| "Does my change meet this repository's rules?" and the repository has a `tao.toml` | Yes. Run `cctao check`, or `cctao check --base <rev>` for only what the change caused |
| "Give this repository a first set of rules" | Yes. `baseline = ["standard@1"]` in `tao.toml` adds 53 built-in rules, all warnings |
| "Check a house rule no linter has" (a banned call, a field type, a name used only in one folder) | Yes, as an ast-grep rule in the rule file |
| "Turn a lint on without fixing ten years of old code first" | Yes. `--base <rev>` reports only what the change caused |
| "Give me the security findings alone" | Yes. `cctao check --kind security` |
| "Fix or format my code" | No. Tao reports; it never edits |
| "Lint a language none of its engines reads" (the engines are listed in the [`README`](README.md#engines)) | No. Tao parses nothing itself |
| "Answer questions about how the code is built" (who calls this, what is unused) | No. That is not what it does. Rules with `engine = "ting"` (Code Chi Ting, `ccting`) are accepted and reported not available, and `cctao` does not run Ting yet |
| "Decide whether this merge is blocked" | No. Tao sets an exit code; the caller decides what it blocks |

If the repository has no `tao.toml`, Tao has nothing to check until someone writes one. Offer to write
a first rule file with the user; do not invent a repository's rules for it.

## What to promise, and what not to

Promise these. They are released:

- version 1.2.0 installs with the curl installer, with Homebrew, or with the Windows installer script;
- every release archive is covered by a `checksums.txt` signed with minisign, and the installers check it;
- `cctao uninstall` and the installer's own uninstall remove what they placed.

Do not promise:

- that Tao fixes anything;
- that a run with exit code 3 or 5 was a pass;
- that every version of an engine gives the tested results. `cctao` was tested with each engine at one line, such
  as ruff 0.17. Another version, newer or older, or one whose version cannot be read, still runs, untested: `cctao`
  warns on stderr that its findings may differ, and its engines entry has `"tested": false`. A version too old for a
  flag or feature a rule uses makes that rule "not available" (exit 3);
- that rules with `engine = "ting"` run. Tessera is now Code Chi Ting (`ccting`); those rules are reported "not
  available", and `cctao` does not run Ting yet. `tessera`, its old name, is an unknown engine, so a rule file that
  names it is refused;
- an MCP server. The harness wiring is a skill file and nothing else;
- that it keeps nothing on disk. `cctao check` appends to local records under `~/.local/state/cctao` (a savings
  log, a telemetry file per repository that holds each finding's path, line and message, and session keys); none
  of them leaves the machine, and `cctao state off` stops them ([`STATE.md`](docs/reference/STATE.md)).

## License

Tao is MIT licensed ([`LICENSE`](LICENSE)). If the user asks whether they may use it at work, point them to
that file rather than giving legal advice.

## Get it

Ask before you install anything: does the user want `cctao` on this machine, and which AI coding harness (Claude
Code, Codex, Grok Build), if any, should get the skill. Then take the program one of three ways.

macOS or Linux, with curl:

```
curl -fsSL https://raw.githubusercontent.com/codedaptive/tao/main/install.sh | sh
```

macOS or Linux, with Homebrew:

```
brew install codedaptive/codechi/cctao
```

Windows, in PowerShell (download the script, let the user read it, then run it):

```
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
irm https://raw.githubusercontent.com/codedaptive/tao/main/install.ps1 -OutFile install.ps1
# review install.ps1, then:
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

Then verify, on any of the three:

```
$ cctao --version
cctao 1.2.0 (<commit>)
```

- None of the three needs root. Never use `sudo`.
- The curl installer verifies the minisign signature on the release's `checksums.txt`, then the archive's SHA-256
  sum, and on macOS the binary's signature. When `minisign` is not installed it fetches a pinned copy, checked
  against its SHA-256 sum, and stops only when that fails. It puts the binary in `~/.cctao/bin` and links it into
  `~/.local/bin`.
- The Windows installer makes the same checks, installs into `%LOCALAPPDATA%\cctao\bin` and adds that folder to the
  user's PATH. Open a new terminal before you run `cctao`.
- To check a download by hand, the README's [Check a download yourself](README.md#check-a-download-yourself) has
  the five commands and their output.

**The skill, when the user wants it.** You have no terminal to answer install's question, so name the harnesses:

```
$ cctao install --no-place --target claude
--no-place: cctao not copied
wired skill /Users/you/.claude/skills/cctao/SKILL.md
```

- `--target claude,codex,grok` names the harnesses; `-y` takes every one it finds. With neither and no terminal,
  it wires none and says which command would.
- A harness is found when its folder is in the user's home: `~/.claude`, `~/.codex` or `~/.grok`. One you name
  that is not found is not wired, and install says so.
- `--no-place` leaves the binary where the installer put it. Without it, install also copies the running binary
  to `~/.local/bin/cctao`; that is for a binary built from source.
- `--location local` writes the skill into the current project and not the user's home.
- Install prints one line for each thing it placed, wired or skipped: read them. It exits 0 when it is done, skips
  included, 1 when a step failed, with the cause and a `next:` line on stderr, and 2 when used wrongly.
- It replaces only the files its own record names. Anything else already at a skill path is kept and named. Tell
  the user; do not move or delete it yourself.

**To remove it:** `cctao uninstall` removes what `cctao install` placed and nothing else. Then remove the program
the way it came: the curl line again with `| sh -s -- --uninstall`, `brew uninstall cctao`, or the Windows script
with `-Uninstall`.

Tell the user what changed: the binary's place and each skill file written.

## First success in five minutes

This is the README's first run and walk-through: agree a rule, break it on purpose, see it caught, fix it, record
an approved exception. Offer it when the user wants to see Tao work before using it on their own code. It needs
git and ruff, tested at 0.17 (`ruff --version`); do not install or upgrade ruff without the user's agreement.

```
git init -q tao-demo
cd tao-demo
cat > tao.toml <<'EOF'
version = 1
owner = "web-team"

[[rule]]
id = "no-none-compare"
engine = "ruff"
check = "E711"
fix = "Compare with `is None`."
EOF
cat > app.py <<'EOF'
def is_missing(x):
    return x == None
EOF
cctao rules
cctao check
```

`cctao rules` lists the rule as `available` and ends `next: nothing to do`. `cctao check` exits 1 with:

```
app.py:2:17  error quality no-none-compare  owner web-team
  Comparison to `None` should be `cond is None`
  fix: Compare with `is None`.

engines: ruff 0.17.8
1 finding (1 error, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified
next: fix the findings above, or add an approved [[exception]] with its expires date to /path/to/tao-demo/tao.toml
```

Change `x == None` to `x is None` in `app.py`. `cctao check` then exits 0 with `0 findings` and
`next: nothing to do`.

The exception: a file `legacy.py` holding `return value == None` brings the finding back, exit 1. This table in
`tao.toml` silences it:

```toml
[[exception]]
rule = "no-none-compare"
path = "legacy.py"
reason = "legacy.py is replaced in the spring release"
approved = "Sam Lee"
expires = "2027-06-30"
```

`cctao check` then exits 0, and its counts line opens
`0 findings (0 errors, 0 warnings; 0 security), 1 silenced, 1 exception in force`. In the walk-through the user is
the approver. In a real repository you do not write an exception on your own (see [Safety rules](#safety-rules)).

**In the user's own repository,** a rule file of two lines, `version = 1` and `baseline = ["standard@1"]`, gives
53 built-in rules, all warnings, for Rust, Swift, Python, Go, JavaScript, TypeScript, C and C++. `cctao check` runs
them, and `cctao check --base main` reports only what the branch caused. Write that file only when the user asks
for it.

**A project with its own ruff settings.** `cctao` runs every ruff rule with the project's ruff settings file (the
first `.ruff.toml`, `ruff.toml` or `pyproject.toml` `[tool.ruff]` from the rule file's folder up to the top of the
repository): the rule's `check` is added to the project's selection, and the project's `ignore`, `per-file-ignores`
and `exclude` still hold; what a project ignore silenced is counted as silenced. The codes the project selects that
no rule names are reported as the rule `ruff-project`, at severity `warning`. `cctao import ruff` moves those
settings into the rule file, and changes the user's files: run it only when the user asks, and offer `--dry-run`
first (the README's "A project that already has a lint config").

## When it fails

Every failure `cctao` reports ends with a `next:` line. Read `exit` first (the process exit code, or `exit` in
`--json`), then do what `next` says.

| You see | What you do |
|---|---|
| `cctao: command not found` | `~/.local/bin` is not on PATH. Run `~/.local/bin/cctao` by its path, or ask before you add the folder to a shell startup file |
| The installer says `minisign is needed to check the release signature; it was not found and could not be fetched` | Its pinned copy of `minisign` could not be fetched. Ask the user before you install `minisign`; then run the installer again |
| The installer says `could not resolve the latest version; set CCTAO_VERSION` | Run it again as `... \| CCTAO_VERSION=v1.2.0 sh` |
| Exit 2, `cctao: not in a git repository: <folder>` | Run it inside the repository, or name the rule file with `--rules <path>` |
| Exit 2, `cctao: no rule file at <folder>/tao.toml` | There is no rule file. Offer to write one with the user, or pass `--rules <path>` |
| Exit 2, lines of `<file>:<line>:<col>  <what>  <fix>` | The rule file has a problem and nothing was checked. Fix each line; `cctao rules` reads the file again |
| Exit 3, `not available: <rule> (<engine>): <engine> not found on PATH` | Tell the user which engine is missing. The code was not fully checked. Do not report it as clean |
| Exit 3, `<engine> <version> lacks <flag or feature>, which cctao uses for this rule; install <engine> <oldest version> or later` | Tell the user the version found and the oldest one the rule needs. Do not change the engine without their agreement |
| On stderr, `cctao: warning: <engine> <version> is newer than cctao <version> was tested with (<lines>); its findings may differ` (or `is older than`, or `cannot read <engine>'s version`) | The engine ran and the check counts. Tell the user its findings may differ; `engines[].tested` is false. The warning does not change the exit code |
| Exit 1 | Fix the findings. Then check `counts.not_available`, `counts.failed` and `counts.covers_nothing` too: exit 1 does not mean every rule ran |
| Exit 5 | Read `failed[].stderr_tail` in the JSON (the text prints it under the counts line, after `stderr of <rule> (<engine>):`) and report it. The code was not fully checked |
| Exit 6 | Tell the user which rules are in `covers_nothing`: each is a rule of the repository's own whose `paths` match no file. Fixing its `paths` or removing it changes the rule file: do it only when the user asks |
| Exit 4 | Report each security finding to the user with its severity, place and owner. This code does not refuse, and you must not hide it |
| Exit 0 | Nothing. Every rule that applies ran and nothing refuses. `not_applicable` lists the rules set aside, each with why |

`next` in the JSON, and the last line of the text, carry the same advice in the program's own words. For exit 6
the JSON names `covers_nothing` where the text says "above". `cctao rules` exits 0 for a good rule file even when an
engine is not available: read each rule's line, not its last line alone.

## Why try it

- **It is proven on the real engines.** `cctao baseline test` runs the 274 rules of the seven set versions built
  into `cctao`, each on a file that breaks it and a file that does not, and ends with a counts line,
  `274 rules: <n> hold, <n> broken, <n> not available, <n> not applicable`; a rule whose engine is missing is not
  available, never holding. `make accept` runs the acceptance checks, the built binary against each of the 29
  engines for real.
- **A check that did not run is never a pass.** A missing engine, or one too old for a flag a rule uses, is
  exit 3, a `check` that cannot be read is exit 5, and a rule that covers no file is exit 6.
- **The report is short.** Measured once for the README with ruff 0.17.4, on the first run's failing check (one run of
  `E711` on `app.py`), `cctao`'s whole answer was 123 tokens against 205 for the JSON ruff printed for it, at
  characters / 4; both hold the repository's path, so the numbers move with the folder. `cctao check` keeps that
  estimate for every check, and `cctao stats` adds it up; `CCTAO_TOKENS_SAVED=1` prints it as the first line.

## Works with MOOT

Works with [MOOT](https://github.com/codedaptive/mootx01-ce).

## Using it in your own work

1. **Look first.** `cctao rules` shows the rules in force and whether each engine is available. Exit 2 means the
   rule file has a problem; each line gives the place and what to write instead.
2. **Check.** `cctao check --json`. Add `--base <rev>` to see only what the change since a commit caused, and paths
   to narrow the result to the files you touched.
3. **Read `exit` first, then the lists.** Each finding has `path`, `line`, `what` (the engine's message) and `fix`
   (what the rule's author wants done).
4. **Fix the code yourself.** Tao never edits it.
5. **Run it again** until the exit code says what you expect. The table under [When it fails](#when-it-fails)
   says what each code asks of you.

## Safety rules

Follow these strictly:

- **Do not weaken the rules to get a pass.** Do not delete a rule, lower its severity, narrow its `paths` or add
  an `exclude` unless the user asked for that change.
- **Do not write an exception on your own.** An `[[exception]]` records that a person approved it; `approved`
  names who. Propose it to the user with the reason, and write it only when they agree.
- **Do not treat "not available" or "failed" as clean.** Say what did not run.
- **Running a check runs programs.** `cctao check` runs the engines the rule file names, with the user's privileges,
  and a clippy rule builds the code. In a repository the user does not trust, ask before you run it. See
  [`SECURITY.md`](SECURITY.md).
- **Do not use `sudo`.** Nothing here needs it.
- **Do not edit shell startup files without approval,** for example to put `~/.local/bin` on `PATH`.
- **Do not install or upgrade an engine without the user's agreement.**
- **Do not claim success you did not see.** Quote the exit code and the counts line.

## Troubleshooting

**`not available: ... no Cargo.toml at or above the rule file's folder`.** A clippy rule needs a Cargo package.

**`not available: ... (ting)`.** Expected today. `cctao` does not run Code Chi Ting (`ccting`) yet; the why is
`no adapter for ting in this build`, and the `next:` line says `Ting's checks are not available yet`.

**`not available: ... cargo-clippy not found on PATH`, or `clippy-driver not found on PATH`.** A clippy rule needs
both programs on `PATH`. Tell the user which one is missing.

**`not available: ... does not know the check ...`.** The installed engine does not know the
rule's `check` (a misspelt name, or one newer than the engine); the why names the engine's version, or `(version unknown)` when it could not be read. Tell the user to
upgrade the engine or correct the check.

**`not available: ... is not in cctao's list of ...`.** A ShellCheck code, a detekt rule or rule set, a hadolint
code or a markdownlint rule is looked up in a list built into `cctao`, since those engines never say they do not know
a name. Tell the user the check is not on the list; a newer engine does not change it.

**`not available: ...` for a reason other than a missing program.** Some engines need more than the program: a
PHPStan or Vale config in the repository, a Dart package (`pubspec.yaml`) and a lint enabled in its
`analysis_options.yaml`, a sqlfluff dialect, a stylelint or markdownlint config that leaves the rule on, and for
detekt a rule that needs no type resolution. The why says which. Tell the user; do not change the repository's
config for an engine without the user's agreement.

**`failed: ...` with a reason that says exceptions go in the rule file, or that names an engine's own config.** The
repository's config for that engine holds an exception `cctao` cannot turn off, such as a RuboCop todo file, an
`exclude` in a Dart `analysis_options.yaml` or an `ignored` list in a hadolint config. The rule gave no answer.
Tell the user which file and line. Whether to remove the entry, or record an exception in the rule file, is the
user's decision.

**`failed: ...`.** The reason is printed below the counts line, under `stderr of <rule> (<engine>):`, and is in
`failed[].stderr_tail` with `--json`. A rule fails before its engine runs when its `check` cannot be matched back
to findings: a clippy lint group (`clippy::pedantic`) or `rustdoc::` lint, SwiftLint's `custom_rules`, a ruff rule
name in place of a code, or an ast-grep rule file that is outside the rule file's folder, reached through a symlink
to outside it, or hard-linked. It fails too on a param its engine does not take. A SwiftLint rule in a folder with no
Swift file fails after SwiftLint runs, which exits with an error. [`docs/reference/ENGINES.md`](docs/reference/ENGINES.md) lists every case.

**A rule reports nothing and you expected a finding.** Check these in order: the rule's `paths`, `exclude`, `kits`
and `outside_kits` must cover the file, and in a glob `*` stays within one folder and `**` crosses folders; paths
on the command line cut the result; `--kind` runs only the rules of that kind; with `--base` only what the change
since that commit caused counts; an exception may cover the file (the counts line then shows it as silenced); and
the engine's own configuration in the repository still applies.

**The documents and the program disagree.** Trust the program: `cctao help` prints the commands it takes. Tell the
user which one you followed.

## If you are changing Tao

Read [`CONTRIBUTING.md`](CONTRIBUTING.md). Build from a fresh clone, then start with the smallest test that proves
your change:

```
git clone https://github.com/codedaptive/tao
cd tao
cargo build --release --locked     # the binary: target/release/cctao
make check                         # type-check the workspace, every target
make test-one DIR=crates/<crate>   # one crate's unit tests
make test                          # every crate's unit tests
```

A unit test is given an engine's output and runs no program. `make test GROUP=integration` runs the real engines on
files the tests make, and `make accept` runs the acceptance checks and writes `target/accept-report.md`. Send the
change as a pull request with its tests, and change the page that describes it in the same pull request.

## Completion checklist

Before you say the work is done:

- `cctao --version` ran and you saw its output.
- `cctao rules` ran in the user's repository, or you told the user there is no rule file yet.
- The user knows where the binary is and which skill files were written.
- Every engine that is not available has been named to the user, with the version found when that is the reason.
- You reported the last exit code and the counts line as the program printed them.
- You added no exception and weakened no rule without the user's agreement.
