<img src="docs/assets/tao-hero.png" alt="Code Chi Tao: your code rules, enforced on every change. No reviewer has to remember them." width="100%">

<div align="center">

# Code Chi Tao

### One command that checks code against the rules a repository chose, and says how to fix what it finds.

[code-chi.ai/tao](https://code-chi.ai/tao) · [Get it](#get-it) · [First success](#first-success-in-five-minutes) · [Commands](#commands) · [The rule file](#the-rule-file) · [Contributing](#contributing)

</div>

Code Chi Tao (`cctao`) checks code against the rules a repository has chosen to enforce, and reports what it finds,
each finding with the fix the rule's author wrote. It runs the checkers you already have (clippy, SwiftLint, ruff,
ast-grep and 25 more) as programs, reads their answers into one report, and never edits the code.

[![release](https://img.shields.io/github/v/release/codedaptive/tao?label=release&color=success)](https://github.com/codedaptive/tao/releases)
![platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

Built and released for macOS, Linux and Windows; its test suite runs on macOS today, with Linux and Windows next.

> **Status:** version 0.7.3 is released for macOS, Linux and Windows. Every archive is covered by a minisign-signed
> `checksums.txt`. MIT licensed (see [Status and license](#status-and-license)).

## Get it

`cctao` is one program, with no service and no account. Take it one of three ways.

**macOS or Linux, with curl:**

```
curl -fsSL https://raw.githubusercontent.com/codedaptive/tao/main/install.sh | sh
```

**macOS or Linux, with Homebrew:**

```
brew install codedaptive/codechi/cctao
```

**Windows, in PowerShell.** Download the installer script, read it, then run it:

```
[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
irm https://raw.githubusercontent.com/codedaptive/tao/main/install.ps1 -OutFile install.ps1
# review install.ps1, then:
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

Then check it, on any of the three (on Windows, in a new terminal):

```
$ cctao --version
cctao 0.7.3 (33a07d2f2f37)
```

That is the version and the commit it was built from. Now go to
[First success in five minutes](#first-success-in-five-minutes).

### What each installer does

- **The curl installer** picks the release archive for your system, `cctao-<version>-<os>-<arch>.tar.gz` (`macos` or
  `linux`; `arm64` or `x86_64`). It verifies the minisign signature on the release's `checksums.txt`, then the
  archive's SHA-256 sum against that file, and on macOS that the binary is signed by Codedaptive and that Gatekeeper
  accepts it. Then it puts the binary in `~/.cctao/bin` and links it into `~/.local/bin`. It needs `minisign`, and
  says how to get it when it is missing. `CCTAO_VERSION=v0.7.3` installs a given release, and `CCTAO_INSTALL_DIR`
  and `CCTAO_BIN_DIR` choose the folders. Run the command again to upgrade.
- **Homebrew** installs the same archive, checked against the SHA-256 sum in the formula.
- **The Windows installer** downloads `cctao-<version>-windows-x64.zip` (or `-windows-arm64.zip`) and makes the same
  signature and sum checks, fetching a pinned copy of `minisign` when you have none. It installs `cctao.exe` into
  `%LOCALAPPDATA%\cctao\bin` and adds that folder to your user PATH. `-ExecutionPolicy Bypass` applies to that one
  run and changes no system setting.

The curl installer prints this (macOS on Apple silicon; your home folder in place of `/Users/you`):

```
Installing cctao v0.7.3 (macos-arm64)...
Signature and comment signature verified
Trusted comment: timestamp:1796797357	file:checksums.txt	hashed
Installed  /Users/you/.cctao/bin/cctao
Linked     /Users/you/.local/bin/cctao
Quarantine attribute set on /Users/you/.cctao/bin/cctao (Gatekeeper will assess it on first run)

cctao 0.7.3 (33a07d2f2f37)

Next, optionally: wire the cctao skill into your AI coding harnesses (Claude Code, Codex, Cursor):
  cctao install --no-place
```

### Check a download yourself

Each release holds six archives, `checksums.txt` and its signature `checksums.txt.minisig`. To check one by hand:

```
V=v0.7.3
curl -fsSLO https://github.com/codedaptive/tao/releases/download/$V/cctao-$V-macos-arm64.tar.gz
curl -fsSLO https://github.com/codedaptive/tao/releases/download/$V/checksums.txt
curl -fsSLO https://github.com/codedaptive/tao/releases/download/$V/checksums.txt.minisig
minisign -Vm checksums.txt -P RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
shasum -a 256 --ignore-missing -c checksums.txt
```

```
Signature and comment signature verified
Trusted comment: timestamp:1796797357	file:checksums.txt	hashed
cctao-v0.7.3-macos-arm64.tar.gz: OK
```

The key is the one in [`distribution/minisign.pub`](distribution/minisign.pub). On Linux,
`sha256sum --ignore-missing -c checksums.txt` checks the sum. On Windows, compare
`(Get-FileHash .\cctao-v0.7.3-windows-x64.zip -Algorithm SHA256).Hash` with the zip's line in `checksums.txt`. Each
archive holds the program (`cctao`, or `cctao.exe` in the two Windows zips), `LICENSE` and `README.md`: put the
program in a folder on your PATH.

### Wire it into an AI coding harness

This step is optional. It writes a skill file that tells Claude Code, Codex or Cursor how to run `cctao` and read
its report:

```
cctao install --no-place
```

At a terminal it asks which of the harnesses it found to wire. With no terminal, name them:

```
$ cctao install --no-place --target claude
--no-place: cctao not copied
wired skill /Users/you/.claude/skills/cctao/SKILL.md
```

- A harness is found when its folder is in your home: `~/.claude`, `~/.codex` or `~/.cursor`. One you name that is
  not found is not wired, and install says so.
- `--target claude,codex,cursor` names the harnesses, and `-y` takes every one it found.
- `--location local` writes the skill into the current project (`.claude/skills/cctao/SKILL.md`) and not your home.
- `--no-place` leaves the binary where your installer put it. Without it, `cctao install` also copies the running
  binary to `~/.local/bin/cctao`, which is what you want for a binary you built yourself
  ([Contributing](#contributing)). It skips that copy for a binary under `/opt/homebrew` or `/usr/local`, and after
  the curl installer, whose link is already at that path.
- `--mode skill` is the only mode: a skill file, no MCP server. Its text is compiled into the binary.
- Install records what it placed in `~/.local/state/cctao/installed` and replaces only the files that record names.
  Anything else already at one of those paths is kept, and install says so.
- It prints one line for each thing it placed, wired or skipped. It exits 0 when it is done, skips included, 1 when
  a step failed, with the cause and a `next:` line, and 2 when used wrongly.

### Remove it

`cctao uninstall` removes what `cctao install` placed and nothing else: the skill files, a binary it copied, the
folders install made once they are empty, and the record. Then remove the program the way you got it:

```
cctao uninstall
curl -fsSL https://raw.githubusercontent.com/codedaptive/tao/main/install.sh | sh -s -- --uninstall
```

With Homebrew the second line is `brew uninstall cctao`. On Windows, run the installer script again with
`-Uninstall`; it runs `cctao uninstall` for you and takes the folder off your PATH. The logs `cctao check` wrote
stay in `~/.local/state/cctao` ([What cctao keeps](#what-cctao-keeps)); delete that folder to remove them.

## First success in five minutes

You agree one rule, break it on purpose, see it caught, fix it, and then record an approved exception. You need
git and ruff 0.17 (`ruff --version` says which you have; `pipx install "ruff==0.17.*"` gets it). `cctao` runs an
engine only at a version it was tested with, and for ruff that is 0.17.

**1. Agree the rule.** Make a repository and write the rule file, `tao.toml`:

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
```

```
$ cctao rules
rule file: /path/to/tao-demo/tao.toml
rules (1):
  no-none-compare  ruff  quality  error  paths: all files  available
not applicable (0):
exceptions in force (0):
exceptions expired (0):
approvals: not checked (no [approvals])
next: nothing to do
```

The rule is read, and `available` says ruff was found at a tested version.

**2. Break it on purpose.**

```
cat > app.py <<'EOF'
def is_missing(x):
    return x == None
EOF
```

```
$ cctao check
app.py:2:17  error quality no-none-compare  owner web-team
  Comparison to `None` should be `cond is None`
  fix: Compare with `is None`.

engines: ruff 0.17.4
1 findings (1 error, 0 warning; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified
next: fix the findings above, or add an approved [[exception]] with its expires date to /path/to/tao-demo/tao.toml
$ echo $?
1
```

Each finding says where, how severe, which kind, which rule and who owns the file; then ruff's own message; then
the fix from the rule file. The last line says what to do next.

**3. Fix it.**

```
cat > app.py <<'EOF'
def is_missing(x):
    return x is None
EOF
```

```
$ cctao check
engines: ruff 0.17.4
0 findings (0 error, 0 warning; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified
next: nothing to do
$ echo $?
0
```

**4. Record an exception.** An old file breaks the same rule, and the team agrees to leave it until it is
replaced:

```
cat > legacy.py <<'EOF'
def is_unset(value):
    return value == None
EOF
```

`cctao check` now reports `legacy.py:2:21` and exits 1. Write the approval into the rule file, with who approved
it and its last day:

```
cat >> tao.toml <<'EOF'

[[exception]]
rule = "no-none-compare"
path = "legacy.py"
reason = "legacy.py is replaced in the spring release"
approved = "Sam Lee"
expires = "2027-06-30"
EOF
```

```
$ cctao check
engines: ruff 0.17.4
0 findings (0 error, 0 warning; 0 security), 1 silenced, 1 exceptions in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified
next: nothing to do
$ echo $?
0
```

The finding is silenced, and the report counts it: `1 silenced, 1 exceptions in force`. `cctao rules` lists the
exception with its approver and reason:

```
exceptions in force (1):
  no-none-compare  legacy.py  approved: Sam Lee  reason: legacy.py is replaced in the spring release
```

From 2027-07-01 the exception silences nothing: the finding is reported again, and the report lists the exception
as expired. `approved` is shown as you wrote it. Add an `[approvals]` table and `cctao check --base <rev>` checks who
approved each exception a change brings ([Approvals](docs/reference/RULE_FILE.md#approvals-approvals)).
`cctao check --json` prints the same report as one JSON object for a program.

### Now your own repository

Two lines give a repository 53 rules to start from:

```
cd your-repository
cat > tao.toml <<'EOF'
version = 1
baseline = ["standard@1"]
EOF
cctao check
cctao check --base main
```

`standard@1` is a set of rules built into `cctao`, all at severity `warning`, so they report and exit 0. They cover
dead code, suppressions written in the code, bare and blind excepts, complexity, and what a change adds (a sleep, a
retry, a skipped test, a weaker assertion, a wider catch), in Rust, Swift, Python, Go, JavaScript, TypeScript, C and
C++. They run on ast-grep, ruff, clippy and SwiftLint. A rule for a language you have no file of is set aside as not
applicable, and a rule whose engine is missing is named with what to install. `--base main` reports only what your
branch caused, so old findings do not stand in the way. Then add rules of your own beside the set
([The rule file](#the-rule-file)).

## When it fails

Every failure `cctao` reports ends with a `next:` line. Do what it says and run the command again. These are the
ones a newcomer meets:

| You see | It means | Do this |
|---|---|---|
| `cctao: command not found` | `~/.local/bin` is not on your PATH | `export PATH="$HOME/.local/bin:$PATH"`, then `cctao --version` |
| `cctao: minisign is required for release signature verification but was not found.` | The curl installer checks the release's signature with `minisign` | `brew install minisign` or `apt-get install minisign`, then run the installer again |
| `cctao: could not resolve the latest version; set CCTAO_VERSION` | The installer could not ask GitHub for the newest release | `curl -fsSL https://raw.githubusercontent.com/codedaptive/tao/main/install.sh \| CCTAO_VERSION=v0.7.3 sh` |
| Exit 2, `cctao: not in a git repository: <folder>` | `cctao` finds the rule file at the top of a git repository | `cd` into the repository, or `git init`; then `cctao rules` |
| Exit 2, `cctao: no rule file at <folder>/tao.toml` | The repository has no rule file yet | Write `tao.toml` at the top of the repository ([step 1](#first-success-in-five-minutes)); then `cctao rules` |
| Exit 2, a line such as ``<file>:10:1  [[exception]] is missing `expires` `` | The rule file has a problem, at that line and column. Nothing was checked | Fix each line listed; `cctao rules` reads the file again without running an engine |
| Exit 3, `not available: <rule> (ruff): ruff not found on PATH` | The rule's engine is not installed. The code was not fully checked | Install the engine the `next:` line names; `cctao rules` then shows the rule as `available` |
| Exit 3, `ruff 0.18.0 is not a version cctao 0.7.3 was tested with (0.17)` | The engine is installed at a version `cctao` does not run | `pipx install "ruff==0.17.*"`, or the tested version of that engine ([the list](docs/reference/ENGINES.md#what-holds-for-every-engine)); then `cctao rules` |
| Exit 1, with findings | A quality rule at severity `error` was broken | Fix each finding as its `fix:` line says, or record an approved exception; then `cctao check` |
| Exit 5, a line starting `failed: <rule> (<engine>)` | The rule gave no answer: its `check` or `params` were refused, or the engine failed | Read the reason under `stderr of <rule> (<engine>):`, correct the rule, then `cctao check` |
| Exit 6, `covers nothing: <rule> (<engine>)` | The rule's `paths` match no file, so it checks nothing | Fix the rule's `paths` or remove the rule; then `cctao check` |
| Exit 4, with findings | The only errors are security findings. They never refuse | Raise each with its owner; work goes on |

Exit 3 and exit 5 are never a pass: some rule did not run. `cctao help` prints every command and every exit code,
and [Exit codes](#exit-codes) has the order they win in.

## Why try it

A repository's rules are scattered: the lints it turned on, the house rules no stock linter can state, the
exceptions somebody agreed to. Tao puts them in one file and answers with one report.

- **One file holds the agreement.** Each rule names the engine that checks it, where it applies, and the fix text
  shown when it is broken. Each approved exception is a dated table in the same file, never a comment in the code,
  and every report counts them.
- **One report, whichever engine found it.** Text for a person or JSON for a program, a fixed exit code, and a last
  line that says what to do next. 29 engines answer in the same shape.
- **A check that did not run is never a pass.** A missing engine or an untested version is `not available`
  (exit 3), a `check` that cannot be read is `failed` (exit 5), and a rule that covers no file `covers nothing`
  (exit 6).
- **A new rule does not wait for old code.** `--base <rev>` reports only what the change since that commit caused.
- **It is proven on the real engines.** `cctao baseline test` runs the 128 rules of the three sets built into
  `cctao`, each on a file that breaks it and a file that does not, in throwaway repositories. On the 0.7.3 release
  binary it ends:

  ```
  128 rules: 128 hold, 0 broken, 0 not available, 0 not applicable
  ```

  Run it yourself, with ast-grep, ruff, clippy, SwiftLint and git at their tested versions: it reads no rule file
  and checks nothing of yours. The release's acceptance run passed all 80 of its checks, the built binary against
  each of the 29 engines for real; `make accept` runs them and writes the report to `target/accept-report.md`.

For an AI agent the report is also less to read. On the walk-through's failing check, measured for this page,
`cctao`'s whole answer was 128 tokens against 210 for the JSON ruff printed for it: 39% less. `cctao check` keeps
that estimate for every check, and `cctao stats` adds it up ([Tokens saved](#tokens-saved)).

## Part of Code Chi, works with MOOT

Tao is one of the [Code Chi](https://code-chi.ai) tools for teams of coding agents. Tao works beside [MOOT](https://mootx01.ai), the memory layer for coding agents: MOOT keeps what your agents learn from one session to the next. Tao already keeps a local record of every check (which rules ran and what they found) under
`~/.local/state/cctao`; `cctao state` shows it, and nothing leaves your machine. A MOOT-aware mode, off by default,
will file each check's broken rules in MOOT so a team learns which rules its agents keep breaking. Without MOOT,
`cctao` works exactly as it does today.

## Who it is for

- **A person or an AI coding agent working in a git repository** who wants one command that answers "does this
  code meet the rules here, and if not, what do I change?"
- **A team with house rules** that a stock linter cannot say ("no stored Bool on a persisted type", "only this
  folder may start git"), written once as ast-grep rules and enforced beside the stock lints.
- **A team turning a rule on in old code:** `--base <rev>` reports only what the change since that commit caused:
  rules with findings are run again on that commit and the findings it already had are left out, so a rule can stop
  new cases before the old ones are cleaned up. Add `--added-lines` to report only findings on lines added since
  then, without running the base.
- **A script or CI step that decides what blocks:** the exit code says what kind of result it was, and security
  findings have their own code that never refuses.

## What it is not

- **Not a linter and not a parser.** Tao parses no source code. Every rule names an engine that does the
  reading, and a rule that has files to check and no engine to check them is reported "not available", or "failed"
  when its `check` or `params` were refused, never clean.
- **Not a fixer or a formatter.** It never edits the code it checks. There is no `--fix`.
- **Not a gate.** It reports and sets an exit code. What a finding blocks belongs to whoever calls it.
- **Not a service.** No daemon, no cache, no network code. The one thing a check reads back is its session's list of
  the engine runs it already counted (see [Tokens saved](#tokens-saved)). Otherwise it only appends lines it never
  reads: one to a savings log, which `cctao stats` reads, and one to a telemetry file, both on your own disk (see
  [The telemetry file](#the-telemetry-file)).
- **Not an installer for the engines.** You install clippy, SwiftLint, ruff, ast-grep and the others yourself; the
  [Engines](#engines) section lists the program each one needs.

## Tokens saved

Each `cctao check` that ran an engine for a rule other than a `watch` rule estimates the tokens it saved: its own
answer against the raw output of the engines it ran, at characters / 4. It is an upper bound, the saving against
reading that output whole, and it is never below 0.

- **The line is off by default.** `CCTAO_TOKENS_SAVED=1`, or `savings_line = true` in `~/.config/cctao/config.toml`,
  opens the text output with it; `CCTAO_TOKENS_SAVED=0` keeps it off whatever the file says:

  ```
  [cctao] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K engine run(s) ≈ B tok (estimate)
  ```

- **The estimate is always kept.** `--json` carries it as `saved`, on or off. Each such check appends one line (time,
  folder, verb, output and baseline tokens, session) to `~/.local/state/cctao/savings.jsonl`, unless recording is off
  ([What cctao keeps](#what-cctao-keeps)). `cctao check` never reads it back.
- **`cctao stats`** adds it up: tokens saved per repository and in total, most saved first, for the last 7 days or
  `--since <n>d`, `<n>h` or `YYYY-MM-DD`; `--json` gives the same figures. It says they are estimates and how they are
  counted.
- **Sessions.** With `CCTAO_SESSION` set to a plain file name (not empty; no `/`, `\`, `:`, NUL or `..`), an engine
  run counts once per session: run again on the same files, it counts 0; change a file it checked and it counts again.
  The runs a session counted are kept in `~/.local/state/cctao/sessions/<CCTAO_SESSION>.keys`. Without a session every
  run counts. `CCTAO_SESSION` never turns the line on.
- A `watch` rule's run is not counted: cctao reports nothing a watch rule finds, so no one would have read that output.

The arithmetic, the JSON fields and the log line: [`docs/reference/OUTPUT.md`](docs/reference/OUTPUT.md#tokens-saved).

## The telemetry file

Each `cctao check` that ends in a report appends one JSON line, after it has printed, to
`~/.local/state/cctao/telemetry/<root>.jsonl`. `<root>` is the id of the commit HEAD's first-parent line starts
from, so every clone and worktree of a repository writes to the same file. The line holds the run (time, version,
the rule file's folder, HEAD, the base and its mode, `--kind`, the paths, the exit code, the engines that ran) and, for each rule,
its severity, what it came to, and its kept findings: path, line and the engine's message. A `watch` rule's
findings are reported nowhere else.

- `cctao check` never reads the file, and its output never names it; only `cctao state` reads it, to show what it
  holds. `cctao uninstall` leaves it.
- A run that exits 2 writes no line, and neither do `cctao rules`, `cctao baseline test` or install. With no `HOME`, before
  the first commit, or when the file cannot be written, there is no line, nothing is said, and the output and exit
  code are the same.
- A shallow clone writes a file of its own. Two repositories that share a root commit, such as a fork that kept its
  history, share one. In a history with more than one root, a branch whose first-parent line ends in another root
  writes another file. Its size is bounded as below.

The line and its fields: [`docs/reference/OUTPUT.md`](docs/reference/OUTPUT.md#the-telemetry-file).

## What cctao keeps

cctao keeps its files in `~/.local/state/cctao` (`%USERPROFILE%\.local\state\cctao` on Windows): `savings.jsonl`,
`telemetry/<root>.jsonl` (one per repository), `sessions/<session>.keys` and `installed`. `cctao state` shows where
that folder is and what each file holds; `--json` gives the same as one object.

- **What a line holds:** a savings line has the time, folder, verb, output and baseline tokens and session. A
  telemetry line has the time, version, folder, head, base and its mode, kind, paths, exit, engines, and each rule's
  state with its findings' path, line and message. A keys line has a rule, its engine and hashes of the files its
  run read.
- **The bound:** each log holds at most 16 MiB. A line that would pass it renames the file to `<name>.1`, replacing
  the old one, so each log takes at most 32 MiB. When `<name>.1` is a link or not a regular file the rename is refused and nothing is
  written. A keys file past 16 MiB starts anew, and keys files unchanged for 30 days are removed when a check writes
  keys.
- **The switch:** `cctao state off` writes `state = false` to `~/.config/cctao/config.toml`, and `cctao state on`
  writes `state = true`; other keys and comments are kept, and a file that does not parse is exit 2 with "fix or
  remove <file>". A `config.toml` that is a symbolic link (on Windows any reparse point) or not a regular file, or a
  `.config` or `.config/cctao` that is a link or not a folder, is refused the same way, exit 2 with the why and "fix
  or remove <the entry refused>", and nothing is written; `cctao check` still reads the file through a link. With
  recording off, `cctao check` reads and writes nothing in the state folder: no savings line, no telemetry line, no
  keys, and `saved` counts 0. Its findings and exit code are the same. The install record is not
  recording: install and uninstall still write it.

## Commands

| Command | What it does |
|---|---|
| `cctao check [--rules <path>] [--base <rev> [--added-lines]] [--kind quality\|security] [--json] [<path>...]` | Runs every rule's engine and prints the report |
| `cctao rules [--rules <path>] [--json]` | Reads and checks the rule file; lists each rule, whether its engine is available, the baseline rules that are not applicable here with why, the exceptions in force and those expired, and whether approvals are checked. Runs no engine |
| `cctao rules --loosened --base <rev> [--rules <path>] [--json]` | Lists how the rule file was loosened since that commit: a rule gone, a severity lowered, paths narrowed, an exception added or its date moved later, a baseline set dropped, and the rest in [`OUTPUT.md`](docs/reference/OUTPUT.md#cctao-rules---loosened). Runs no engine |
| `cctao baseline test [--set <name@version>] [--json]` | Tests the rules of the baseline sets built into `cctao` on the cases each set carries, each case in a throwaway git repository. With no `--set` it tests the ready sets (`house@1`, `house@2`, then `standard@1`); `--set` tests the one set it names, such as `--set standard@1`. Reads no rule file and checks nothing of yours |
| `cctao state [--json]` | Shows the state folder and what each file in it holds (see [What cctao keeps](#what-cctao-keeps)) |
| `cctao state off\|on` | Turns recording off or on: writes `state = false` or `state = true` in `~/.config/cctao/config.toml` |
| `cctao stats [--since <period>] [--json]` | Tokens saved, per repository and in total, from the savings log (see [Tokens saved](#tokens-saved)) |
| `cctao install [--no-place] [--target claude,codex,cursor] [--mode skill] [--location local] [-y]` | Wires the harness skill, and copies the binary to `~/.local/bin/cctao` unless `--no-place` is given (see [Wire it into an AI coding harness](#wire-it-into-an-ai-coding-harness)) |
| `cctao uninstall` | Removes what install placed |
| `cctao help` | The usage text. Also `--help`, `-h`, or no arguments |
| `cctao --version` | The version and the commit |

| Flag | Meaning |
|---|---|
| `--rules <path>` | The rule file to read. Without it: `tao.toml` at the top of the git repository that holds the current folder |
| `--base <rev>` | A commit, branch or tag. Only the findings the change since it caused are reported: each rule that found something is run again on that commit with the same paths, and a finding it already had there is left out. Change rules (the git engine, ast-grep count mode) are not run on the base. A rule that fails or is not available on the base is failed, `on the base <commit id>: <why>`, exit 5. Without it, a rule with `only_with_base = true` reports nothing and is not applicable (counted in text, listed in `not_applicable` in JSON). With `cctao rules --loosened`, the commit whose rule file the working one is compared with |
| `--added-lines` | Only with `--base`: keep a finding only on a line added since that commit (lines that differ between it and your working tree, committed or not, and every line of an untracked file git does not ignore); nothing runs on the base. Without `--base` it is exit 2, `--added-lines needs --base <rev>` |
| `--kind quality\|security` | Run only the rules of that kind. `--kind security` is the security rules alone over the tree |
| `--json` | Print the report as one JSON object on one line |
| `<path>...` | Files or folders. Findings are cut to these paths, and each engine that can be given paths runs on them alone; a rule with no file under them is not applicable ([`ENGINES.md`](docs/reference/ENGINES.md#what-holds-for-every-engine) says how each engine is narrowed) |

Flags come after the command. Every finding's path in a report is relative to the rule file's folder. With no
paths given, `cctao check` covers the whole tree even when you start it in a subfolder. A path you give is taken from
the current folder and must be inside the rule file's folder. With `--rules`, `cctao` also works outside a git
repository; only `--base` needs git.

## The rule file

```toml
version = 1
owner = "platform"

[kits.deploy]
paths = ["deploy/**"]
owner = "deploy-team"

[[rule]]
id = "git-only-in-deploy"
engine = "ast-grep"
check = "rules/git-only-in-deploy.yml"
paths = ["**/*.rs"]
outside_kits = ["deploy"]
severity = "error"
fix = "Run git through the deploy kit; only deploy starts git."

[[exception]]
rule = "git-only-in-deploy"
path = "tools/release.rs"
reason = "the release tool is rewritten in 2.0"
approved = "who approved it"
expires = "2027-03-31"
```

| Key of a `[[rule]]` | Meaning |
|---|---|
| `id` | The rule's name in every report: lower-case letters, digits and `-`, unique in the file |
| `engine` | `clippy`, `swiftlint`, `ruff`, `ast-grep`, `shellcheck`, `git`, `pylint`, `clang-tidy`, `golangci-lint`, `gitleaks`, `cargo-audit`, `vulture`, `periphery`, `eslint`, `mypy`, `pmd`, `detekt`, `rubocop`, `phpstan`, `dart`, `actionlint`, `sqlfluff`, `hadolint`, `yamllint`, `vale`, `stylelint`, `markdownlint`, `cargo-metadata`, `swift-package` or `tessera` (what each runs: [Engines](#engines)) |
| `check` | What the engine is asked. clippy: one lint the toolchain lists (`clippy::bool_comparison`), or `warnings` for every warning clippy reports; not a lint group. SwiftLint: one rule identifier (`force_cast`). ruff: a rule code, a code prefix or `ALL` (`E711`, `E7`), or several joined by commas. ast-grep: the path of a rule file inside the rule file's folder. ShellCheck: one code (`SC2086`). git: `test_ratio` or `co_change`. pylint: one message id (`C0121`). clang-tidy: one check name (`bugprone-branch-clone`). golangci-lint: linter names (`staticcheck`, or `staticcheck,govet`). gitleaks: rule ids (`aws-access-token`, or several joined by commas). cargo-audit: an advisory id (`RUSTSEC-2023-0071`) or a kind (`vulnerability`, `unmaintained`, `unsound`, `notice`, `all`). vulture: one code (`V104`). Periphery: one result hint (`unused`) or `all`. ESLint: one rule id (`no-var`). mypy: one error code (`arg-type`). PMD: Java rule or category references (`category/java/bestpractices.xml/UnusedPrivateField`). detekt: rule or rule-set names (`MagicNumber`). RuboCop: full cop names (`Lint/UselessAssignment`). PHPStan: a level (`0` to `10`, or `max`). dart: one diagnostic code or lint name (`unused_local_variable`). actionlint: one kind (`expression`). sqlfluff: one rule code, name or group (`LT01`). hadolint: one `DL` code (`DL3006`). yamllint: one rule id (`line-length`). Vale: one rule (`Vale.Spelling`). stylelint: one rule name (`color-no-invalid-hex`). markdownlint: one rule id or alias (`MD013`). cargo-metadata and swift-package: `layers` |
| `fix` | The text shown with each finding |
| `severity` | `error` (the default), `warning` or `watch`. A `watch` rule runs, but nothing it finds is reported and it never sets an exit code |
| `kind` | `quality` (the default) or `security`. A security rule needs a top-level `owner` |
| `paths` | The files the rule covers, as globs; all files when absent |
| `exclude` | Globs the rule leaves out |
| `kits` | The rule applies only inside the named kits |
| `outside_kits` | The rule applies everywhere except inside the named kits: "this is named only inside kit Y" |
| `config` | The engine's own config file, passed to SwiftLint, ruff, ShellCheck, pylint, clang-tidy, golangci-lint, gitleaks, ESLint, RuboCop, sqlfluff or stylelint as written; for mypy, detekt, PHPStan, actionlint, hadolint, yamllint and Vale, the config the run is built on, in place of the one `cctao` would find in the repository. The other engines take none, and a markdownlint rule that names one fails |
| `params` | Values for the engine: names filled into an ast-grep rule (such as a list of type names), `allow` (lints left out) and `max_nesting` for clippy, `max_complexity` for ruff and swiftlint, `max_lines` for swiftlint, `max_ratio`, `floor` and `test_paths` for git's `test_ratio`, `changed` and `with` for git's `co_change`, `layers` and `place` for cargo-metadata and swift-package. Every other engine takes none |

`version = 1` is required, and so are a rule's `id`, `engine`, `check` and `fix`. A kit is a named set of paths,
`[kits.<name>]`, with an optional `owner`. A finding's owner is the owner of the first kit that holds its file, else
the top-level `owner`.

An exception names one rule and one file. `reason`, `approved` and `expires` are required, and an optional `what`
limits it to the findings whose message contains that text. A finding it covers is counted as silenced and left out
of the findings; the JSON report lists it under `silenced` with the exception that covered it. `expires`, written
`"YYYY-MM-DD"`, is the exception's last day, in UTC; a rule file with an exception that has none is a problem, and
`cctao` exits 2. From the day after, the exception silences nothing and its findings are reported again, unless a
later exception in the file covers them. `cctao check` lists it on an `expired: <rule> <path> (expired <YYYY-MM-DD>)`
line (under `expired` in JSON), counts it as expired, and leaves it out of the exceptions in force.

A rule file can also take a baseline set, a list of rules built into `cctao`: `baseline = ["standard@1"]` at the top
level adds that set's 53 rules, all at severity `warning`, ahead of the file's own, and an `[[override]]` changes
one of them (its severity, paths, exclude or params) or turns it off. Their ids start with `tm-`, which a rule of
your own may not. A second set, `house@1`, adds 36 rules (`baseline = ["house@1"]`, or both sets); five of them
need params from your file and are not applicable until an `[[override]]` gives them. `house@2` is those 36 and
three warnings for a comment, or a string in test code, that a change adds and that cites a register number, a fact
id or a "(name, date)" label instead of saying the reason; a file takes `house@1` or `house@2`, not both. See
[Baseline sets](docs/reference/RULE_FILE.md#baseline-sets).

A rule file with a problem is never half-used: `cctao` lists every problem as `file:line:col  what  fix`, runs
nothing, and exits 2.

Every key, the glob rules and every problem `cctao` reports: [`docs/reference/RULE_FILE.md`](docs/reference/RULE_FILE.md).

## Exit codes

`cctao check` ends with one of these:

| Code | Meaning |
|---|---|
| 0 | Nothing to refuse. Warnings alone end here |
| 1 | A quality rule at severity `error` was broken |
| 2 | The command was used wrongly, or the rule file has a problem |
| 3 | A rule was not available, most often because its engine is not installed |
| 4 | The only errors are security findings. A security finding is reported with its severity, place and owner, and never refuses |
| 5 | A rule failed: its engine gave no answer, or its `check` could not be used |
| 6 | A rule of your own covers nothing: no file it checks is in its scope |

When more than one applies, the first of 2, 1, 5, 3, 4, 6 wins. So exit 0 means every rule that is not at severity
`watch` ran or is listed under `not_applicable`, and exit 4 the same except that a rule may cover nothing. Exit 1 does not: read the
`not available`, `failed` and `covers nothing` counts as well.

`cctao check` ends with a `next:` line that says what to do, and `--json` carries the same text as `next` beside
`exit` (for exit 6 it names `covers_nothing` where the text says "above"). For a failed rule the text also prints why, under the counts line. The text and JSON shapes in full:
[`docs/reference/OUTPUT.md`](docs/reference/OUTPUT.md).

`cctao rules` exits 0 when the rule file is good and 2 when it is not. `cctao rules --loosened` exits 0 when nothing
loosened, 1 when something did, and 2 for a bad `--base` or a rule file it cannot read. `cctao install` and `cctao uninstall` exit 0 when
done, 1 when a step failed, and 2 when used wrongly. `cctao baseline test` exits 0 when every rule holds, 1 when a rule
is broken, 2 when used wrongly or the set or version is unknown, and 3 when nothing broke but a rule was not
available or not applicable.

## Engines

| Engine | What Tao runs | Checks |
|---|---|---|
| `clippy` | `cargo clippy` in the nearest folder, at or above the rule file's, with a `Cargo.toml` | Rust |
| `swiftlint` | `swiftlint lint` in the rule file's folder | Swift |
| `ruff` | `ruff check` in the rule file's folder | Python |
| `ast-grep` | `ast-grep scan` with your rule file, its `params` filled in | Any language ast-grep reads; rules about the shape of code |
| `shellcheck` | `shellcheck` on the shell scripts git lists in the rule file's folder, for a code on `cctao`'s list of ShellCheck 0.11.0's codes | Shell scripts (sh, bash, dash, ksh) |
| `git` | Its own reading of the change since the `--base` commit: the lines it adds, from git's added-line diff and the untracked files git does not ignore (counted whole), and the files it touches | How much test a change adds for its code (`test_ratio`), and whether a change to one set of files came with a change to another, such as an interface and its document (`co_change`). Needs `--base` |
| `pylint` | `pylint` in the rule file's folder, with only the rule's message on | Python |
| `clang-tidy` | `clang-tidy` on the C-family sources git lists that the rule covers, with only the rule's check on; each source needs a `compile_commands.json` or `compile_flags.txt` | C, C++, Objective-C, Objective-C++ |
| `golangci-lint` | `golangci-lint run` in the rule file's folder, with only the rule's linters on, and go kept from downloading anything | Go |
| `gitleaks` | `gitleaks dir` on the rule file's folder, with only the rule's rule ids on; the secret is never printed | Secrets in any file |
| `cargo-audit` | `cargo-audit audit` on the rule file's folder's `Cargo.lock`, against the advisory database already on this machine | Rust dependencies with a RustSec advisory |
| `vulture` | `vulture` in the rule file's folder, leaving out what git ignores and reading none of the repository's config | Dead code in Python |
| `periphery` | A build of the Swift package with `swift`, in a temporary folder, then `periphery scan` on its index, reading none of the repository's config; only on a Swift package inside the repository whose local packages are the repository's own, never fetching a dependency or binary | Dead code in Swift |
| `eslint` | `eslint` on the rule file's folder, with the rule's rule id on, and inline config and the config's ignores off | JavaScript and TypeScript, as the repository's ESLint config sets it up |
| `mypy` | `mypy` on the Python files git lists that the rule covers, with the rule's error code on and its config named, so none outside the repository is read | Python types |
| `pmd` | `pmd check` on the Java files git lists that the rule covers, with only the rule's PMD rules or categories | Java |
| `detekt` | `detekt` on the Kotlin files git lists that the rule covers, with only the rule's detekt rules on and no classpath, so a rule that needs type resolution is not available | Kotlin |
| `rubocop` | `rubocop` in the rule file's folder, with only the rule's cops, then up to three more runs that find what the repository's config hides | Ruby |
| `phpstan` | `phpstan analyse` on the PHP files git lists that the rule covers, at the rule's level, through a config of its own that includes the repository's and empties its ignore and exclude lists | PHP |
| `dart` | `dart analyze` in the rule file's folder, inside a Dart package, keeping the diagnostics of the rule's code; a lint must be enabled in the `analysis_options.yaml` | Dart |
| `actionlint` | `actionlint` on the workflows in the rule file's folder's `.github/workflows` that the rule covers, keeping the errors of the rule's kind | GitHub Actions workflows |
| `sqlfluff` | `sqlfluff lint` on the SQL files git lists that the rule covers, with only the rule's rule on; the repository's own config sets the dialect | SQL |
| `hadolint` | `hadolint` on the Dockerfiles git lists that the rule covers, for a code on `cctao`'s list of hadolint 2.15.1's codes | Dockerfiles |
| `yamllint` | `yamllint` on the YAML files git lists that the rule covers, with the rule's rule turned on over the repository's config | YAML |
| `vale` | `vale` on the files git lists that the rule covers, in the formats Vale reads, with only the rule's rule, through a config of its own built from the repository's | Prose, and the comments in code |
| `stylelint` | `stylelint` on the CSS files git lists that the rule covers, after asking what its config is for each file | CSS |
| `markdownlint` | `markdownlint-cli2` on the Markdown files git lists that the rule covers, under the repository's own markdownlint config | Markdown |
| `cargo-metadata` | `cargo metadata --no-deps --offline` for each `Cargo.toml` git lists that the rule covers; nothing is fetched or built | The layers of a Rust workspace: no package depends, by path, on a package in a higher layer (`layers`) |
| `swift-package` | `swift package dump-package` in the folder of each `Package.swift` git lists that the rule covers, which runs that manifest; nothing is fetched or built | The layers of Swift packages, the same check (`layers`) |
| `tessera` | Nothing | Not available today |

Engines are run as programs. Rules on the same engine with the same `config` and `params` share one run where the
engine can answer each of them in it, so ten ruff rules for ten codes can be one ruff run; each rule still keeps
only its own findings. A rule whose params reach the engine through a temporary file runs alone, even with
identical params: a SwiftLint rule with `max_complexity` or `max_lines`, an ast-grep rule with `params`. A clippy
rule with `max_nesting` shares the one `cargo clippy` pass of the rule file's clippy rules, unless the repository
has a `clippy.toml` of its own, another rule of the pass sets a different threshold, or a
`clippy::excessive_nesting` rule of the pass sets none; then it runs alone
([`ENGINES.md`](docs/reference/ENGINES.md#clippy)). Only clippy, SwiftLint, ruff and ast-grep rules share a run; a
rule of any other engine always runs alone.
Tao links no engine and takes
its findings only from what the engine prints. The report shows the rule's own `severity` and `fix`; the engine's
own severity for a finding is not read.

**Only a tested version of an engine runs.** `cctao` runs an engine at a version in one of its tested lines, such as
ruff 0.17 or ast-grep 0.51. An engine at another version, or one whose version cannot be read, makes its rules "not
available" (exit 3), and the reason names the version found and the tested ones. Every engine's tested line is in
[`docs/reference/ENGINES.md`](docs/reference/ENGINES.md#what-holds-for-every-engine).

**The program each engine needs.** `cctao` installs no engine. It finds each one on your PATH (ESLint first in the
rule file's folder, below), and `cctao rules` shows, for each rule, whether its engine is available:

| Engine in a rule | Program it must find |
|---|---|
| `clippy` | `cargo-clippy` and `clippy-driver` (and `cargo`, which runs it) |
| `swiftlint` | `swiftlint` |
| `ruff` | `ruff` |
| `ast-grep` | `ast-grep` |
| `shellcheck` | `shellcheck` (and `git`, which lists the scripts) |
| `git` | `git` |
| `pylint` | `pylint` |
| `clang-tidy` | `clang-tidy` (and `git`, which lists the sources) |
| `golangci-lint` | `golangci-lint` and `go` |
| `gitleaks` | `gitleaks` |
| `cargo-audit` | `cargo-audit`, and its advisory database already fetched (`cargo audit update-db`): `cctao` never fetches it |
| `vulture` | `vulture` |
| `periphery` | `periphery` and `swift`, which builds the package; the rule file's folder must be inside a Swift package |
| `eslint` | `eslint` and `node`, which runs it. `cctao` runs an executable `eslint` in the rule file's folder's `node_modules/.bin` when there is one (on Windows, npm's `eslint.cmd`), else the one on `PATH` |
| `mypy` | `mypy` (and `git`, which lists the files) |
| `pmd` | `pmd` (and `git`) |
| `detekt` | `detekt` (and `git`) |
| `rubocop` | `rubocop` |
| `phpstan` | `phpstan` and `php` (and `git`); the rule file's folder must hold a PHPStan config, or the rule names one |
| `dart` | `dart` (and `git`); the rule file's folder must be inside a Dart package |
| `actionlint` | `actionlint` (and `git`); `shellcheck` or `pyflakes` too for a rule whose check is that kind |
| `sqlfluff` | `sqlfluff` (and `git`); the repository's sqlfluff config must set a dialect |
| `hadolint` | `hadolint` (and `git`) |
| `yamllint` | `yamllint` (and `git`) |
| `vale` | `vale` (and `git`); the repository must hold a Vale config that uses the rule's style |
| `stylelint` | `stylelint` and `node`, which runs it (and `git`) |
| `markdownlint` | `markdownlint-cli2` and `node`, which runs it (and `git`) |
| `cargo-metadata` | `cargo` (and `git`, which lists each `Cargo.toml`) |
| `swift-package` | `swift` (and `git`, which lists each `Package.swift`) |

**A ShellCheck code is looked up in `cctao`'s own list.** ShellCheck never says it does not know a code, so `cctao`
carries the 510 codes of ShellCheck 0.11.0. A rule whose code is not on that list is reported "not available",
never clean. The same holds for detekt (the 214 rules and 9 rule sets of detekt 1.23.8), hadolint (the 71 `DL` codes
of hadolint 2.15.1; an `SC` code is never on it) and markdownlint (the 53 rules of markdownlint 0.42.2).

**An exception lives in the rule file, not in an engine's config.** For the engines from `eslint` to `markdownlint`
in the table, `cctao` turns off what it can of the engine's own ways to silence a finding: `eslint-disable`,
`rubocop:disable`, `-- noqa`, `# hadolint ignore=`, `stylelint-disable` and `markdownlint-disable` comments, ignore
files, and the ignore lists of a PHPStan, sqlfluff or yamllint config. Where an engine has no switch for one, such
as a RuboCop todo file, an `exclude` in a Dart `analysis_options.yaml`, or an `ignore` in an actionlint config, the
rule fails (exit 5) and the reason names the file. What an engine still honours, such as `@Suppress` for detekt and
`# type: ignore` for mypy, is listed for each engine in
[`docs/reference/ENGINES.md`](docs/reference/ENGINES.md).

**Some engines need more than the program.** A PHPStan or Vale rule needs the repository's own config for that
engine, a dart rule a Dart package, and a sqlfluff rule a dialect set in the repository's config. A detekt rule
that needs type resolution cannot run, since `cctao` gives detekt no classpath; detekt's `Deprecation` rule, for
calls to deprecated Kotlin code, is one of those. Each is reported "not available" with the reason.

**git rules and ast-grep count mode need `--base`.** A git rule judges the change since the commit `--base` names:
`test_ratio` counts the lines it adds, and `co_change` the files it touches. An ast-grep rule in count mode (`params.count`) counts each file's setup and
test lines whole, and reports a file the change adds lines to, at its first added line, against that commit. Without `--base`, one that gets as
far as its run is reported "not available" with the reason `reports only what a change adds; run with --base`.

**Tessera rules are not available today.** A rule with `engine = "tessera"` is accepted in the rule file and, when
it covers a file and has no `params`, is reported "not available", whether or not Tessera is installed: `cctao` neither
runs nor looks for it. With a param it fails (exit 5), since a Tessera rule takes none. The report gives the reason,
and a run with a not-available Tessera rule ends with exit 3 unless a quality error (1) or a failed engine (5) comes
first. The `next:` line says Tessera's checks are not available yet; installing Tessera changes nothing, so run
without those rules. One exception: a Tessera rule with `only_with_base = true`, run without `--base`, is not
applicable instead, like any such rule.

**A `check` that cannot be matched is "failed", never clean.** A clippy lint group or `rustdoc::` lint, SwiftLint's
`custom_rules`, a ruff rule name in place of a code, and an ast-grep rule file outside the rule file's folder each
fail their rule (exit 5) before the engine runs. So does a param the rule's engine does not take. The report says why.
A rule `cctao` can refuse from the rule file alone fails whether or not its engine is installed; the order is in
[`docs/reference/ENGINES.md`](docs/reference/ENGINES.md#the-order-a-rule-settles-in).

**A rule that covers no file runs nothing, and the report says so.** Before any rule runs, `cctao` asks git for the
files of the rule file's folder: the tracked files in the work tree and the untracked files git does not ignore. A
rule that covers none of them is not run (nor is a ShellCheck rule that covers no script, a cargo-audit rule whose
folder has no `Cargo.lock` it covers, a clang-tidy rule that covers no C-family source, or a rule of another engine
`cctao` picks the files for, such as mypy or hadolint, that covers none of that engine's kind of file),
and whether its engine is
installed does not change its result (the engine is still asked its version for the engines list). A rule of your
own is then listed as `covers nothing: <rule> (<engine>)`, is counted, and makes the exit 6 when nothing ranks
above it; the `next:` line says to fix its paths or remove it. A baseline set's rule is not applicable instead:
the text counts it, and `--json` lists it with its why. When git cannot list the files, no rule is settled this way
except a cargo-audit rule, whose `Cargo.lock` is looked for on disk. ESLint and RuboCop differ in one way: their own
config decides which files they read, so a rule of theirs that covers some file is run, and covers nothing when the
engine read none of the rule's files.

**A `check` the installed engine does not know is "not available".** A clippy lint the toolchain does not list
(a `rustdoc::` lint is not among these: it fails, exit 5, as above), or a SwiftLint rule identifier or ruff selector
the installed version rejects, makes the rule not available (exit 3), with the engine's version (or `(version
unknown)` when it could not be read) and the check named. Upgrade the engine or write a check it knows.

The exact command line for each engine, and what counts as a failure:
[`docs/reference/ENGINES.md`](docs/reference/ENGINES.md).

## How it fits Code Chi

[Code Chi](https://code-chi.ai) is a family of small command-line tools for people and AI coding agents who work in one
repository. Each is its own program, does one job and works alone. Tao is the one that checks code against rules.

| Tool | What it does |
|---|---|
| [Code Chi Ting](https://github.com/codedaptive/ting) | Reads the code and graphs it |
| **Code Chi Tao** | Checks the code for lint against standards |
| [Code Chi Jin](https://github.com/codedaptive/jin) | Proves the code via tests and receipts |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | Keeps agents apart and lands their work in plain git |
| [Code Chi Xiu](https://github.com/codedaptive/xiu) | Changes code by name |
| [Code Chi Dan](https://github.com/codedaptive/dan) | Runs a standing team of agents |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | The git library |
| [MOOT](https://github.com/codedaptive/mootx01-ce) | The memory layer for coding agents |

What Tao takes from the others:

- **`ccvcslib`.** Tao is built with it: every question `cctao` asks git about a repository goes through that
  library, pinned by tag in `Cargo.toml`.
- **Code Chi Ting.** A rule file may name `tessera`, Ting's engine name, as an engine. Those rules are "not
  available" today (see above). Nothing else in Tao needs Ting.
- **Dan, Jin, Wuji and Xiu.** Tao needs nothing from them and never runs them.

With none of them installed, `cctao` checks a plain git repository. Its settings outside the rule file are the savings
switch and the recording switch, both in `~/.config/cctao/config.toml`. Its public environment variables are: `HOME`,
which places that file, the savings log, the session keys and the telemetry file; `CCTAO_TOKENS_SAVED`, which turns the
tokens-saved line on or off; and `CCTAO_SESSION`, which names the session a tokens-saved count belongs to (see [Tokens
saved](#tokens-saved)). It finds git and the engines on `PATH` (ESLint first in the rule file's folder's
`node_modules/.bin`).

## For AI agents

[`AI_START_HERE.md`](AI_START_HERE.md) says what to read first, how to decide whether Tao helps, and how to
install and run it for a user. [`llms.txt`](llms.txt) is the index.

## What is in this repository

| Path | What |
|---|---|
| `crates/cli` | The binary: the commands, the output, the exit codes |
| `crates/report` | The report and its counts; new findings only, against a base commit |
| `crates/engines` | One adapter per engine: run it, read its output into findings |
| `crates/rules` | The rule file: read it, check it, scope a rule by path and kit, exceptions; the rule and finding types |
| `crates/procio` | Starts the programs Tao runs; the git questions of `cctao check` and `cctao rules` go through the `ccvcslib` library |
| `tao.toml`, `rules/` | Tao's own rule file and its ast-grep rule: this repository is checked by itself |
| `Makefile`, `scripts/` | The build, test and acceptance targets |
| `install.sh`, `install.ps1` | The installers for a release's packages ([Get it](#get-it)) |
| `.github/workflows/release.yml` | Builds, signs and publishes the packages of each `v*` tag |
| `distribution/minisign.pub` | The public key each release's `checksums.txt` is signed with |
| `docs/` | The reference: [`docs/README.md`](docs/README.md) |

## Contributing

A change is welcome, and so is an issue with no fix in hand: a rule that reported what it should not, missed what
it should catch, or read as clean when an engine did not run. A page here that disagrees with the program is a bug
too.

**Build it from a fresh clone.** You need git, a stable Rust toolchain with cargo, `make` and a POSIX `sh`:

```
git clone https://github.com/codedaptive/tao
cd tao
cargo build --release --locked     # the binary: target/release/cctao
./target/release/cctao --version
```

`./target/release/cctao install` copies that binary to `~/.local/bin/cctao` and offers the harness skill;
`cargo install --path crates/cli --locked` puts it in `~/.cargo/bin` instead.

**Run the tests.** Start with the smallest test that proves your change, then widen:

```
make check                         # type-check the workspace, every target
make test-one DIR=crates/rules     # the unit tests of one crate
make test                          # the unit tests of every crate
make test GROUP=integration        # the tests that touch the disk, git or a real engine
make test GROUP=validation         # the tests of the built binary
make accept                        # the acceptance checks, with a report
```

A unit test is given an engine's output and runs no program, so `make test` needs only cargo. An integration test
runs the real engine on files the test makes, in a throwaway repository it removes. No test reaches the network.
`make accept` builds the binary and runs it against the real engines on throwaway repositories. It writes its report
to `target/accept-report.md` (`ACCEPT_REPORT=<file>` for another place), and fails when a check fails or does not
run, for example when an engine is not installed.

**Send the change.** Open a pull request with the change and its tests, and say what it does and why; for a large
change, open an issue first to check the direction. A change to what a command, a flag, a rule-file key or the
output does changes its page in the same pull request. The repository checks itself: `cctao check` in your checkout
runs its own `tao.toml`.

[`CONTRIBUTING.md`](CONTRIBUTING.md) has the layout of the code, what a change must keep, how the tests are grouped
and the steps to add an engine.

## Security

Tao runs other programs with your privileges, and the rule file decides what they are asked. Read
[`SECURITY.md`](SECURITY.md) before you run it on a repository you do not trust, and to report a vulnerability.

## Status and license

- **Version:** 0.7.3, the one `cctao --version` prints. See [`CHANGELOG.md`](CHANGELOG.md).
- **Proven:** the acceptance checks run the built binary against every engine `cctao` runs, each real: clippy,
  SwiftLint, ruff, ast-grep, ShellCheck, git, golangci-lint, pylint, clang-tidy, vulture, Periphery, gitleaks,
  cargo-audit, ESLint, mypy, PMD, detekt, RuboCop, PHPStan, dart, actionlint, sqlfluff, hadolint, yamllint, Vale,
  stylelint, markdownlint-cli2, cargo (for cargo-metadata) and Swift (for swift-package). The release's run passed
  all 80 checks. They cover a stock lint in Rust, Swift and Python, new findings only against a base commit in both
  compare modes, a house rule in Swift and Rust, an absent engine, an exception, a run with nothing but `PATH` and
  `HOME` set, a security rule, a rule that a command is named only inside one kit, clippy's `warnings` with an
  `allow` list, and, for each of the other 25 engines, a finding that is reported with its rule, place and fix, and
  a rule that is not available when the engine is off `PATH`. They also run `cctao baseline test` on the ready
  sets: all 128 rules of `house@1`, `house@2` and `standard@1` (36, 39 and 53) hold on their own failing and
  passing cases. The tested version of each engine is in
  [`docs/reference/ENGINES.md`](docs/reference/ENGINES.md#what-holds-for-every-engine).
- **Platforms:** each release is built for macOS (arm64 and x86_64), Linux (x86_64 and arm64) and Windows (x64 and
  arm64). The whole test suite and the acceptance checks run on macOS, where every engine runs for real. For Linux
  and Windows the code and every test are type-checked (`make check-cross`), and the release build runs
  `cctao --version` on both; the test suite has not been run there.
- **Not available today:** rules with `engine = "tessera"` (see [Engines](#engines)).
- **License:** MIT; see [`LICENSE`](LICENSE). The software Tao is built with and the lists it carries from other
  projects are named in [`NOTICE`](NOTICE).

---

*Tao is a [Codedaptive](https://codedaptive.com) project.*
