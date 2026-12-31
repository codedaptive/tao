<img src="docs/assets/tao-hero.png" alt="Code Chi Tao. Check the new lines." width="100%">

<div align="center">

# Code Chi Tao

### One command that checks code against the rules a repository chose, and says how to fix what it finds.

[code-chi.ai/tao](https://code-chi.ai/tao) · [First run](#first-run) · [What it touches](#what-it-needs-and-what-it-touches) · [Get it](#get-it) · [Reference](#reference) · [Contributing](#contributing)

</div>

Code Chi Tao (`cctao`) checks code against the rules a repository has chosen, and reports what it finds,
each finding with the fix the rule's author wrote. It runs the checkers you already have (clippy, SwiftLint, ruff,
ast-grep and 25 more) as programs, reads their answers into one report, and never edits the code.

[![release](https://img.shields.io/github/v/release/codedaptive/tao?label=release&color=success)](https://github.com/codedaptive/tao/releases)
![platforms](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-blue)
![license](https://img.shields.io/badge/license-MIT-success)

> **Status:** version 1.2.0, for macOS on Apple Silicon, Linux and Windows. 1.2.0 has no download archives yet:
> build it from the `v1.2.0` tag ([Get it](#get-it)); the installers fetch the latest release, 1.1.1, until 1.2.0's
> archives exist. Every archive is covered by a minisign-signed `checksums.txt`. MIT licensed (see
> [Status and license](#status-and-license)).

## First run

**1. Install it** (macOS or Linux; Homebrew and Windows are under [Get it](#get-it)):

```
curl -fsSL https://raw.githubusercontent.com/codedaptive/tao/main/install.sh | sh
```

This run needs git and ruff too. `cctao` was tested with each engine at these versions:

| Engine | Tested line |
|---|---|
| ruff | 0.17 |
| ast-grep | 0.51 |
| clippy | 0.1.95 |
| SwiftLint | 0.65 |
| git | 2.56 |

The other 24 engines' lines are in [`ENGINES.md`](docs/reference/ENGINES.md#what-holds-for-every-engine).

- A version in the line runs: ruff 0.17.4 is in 0.17.
- Any other version runs untested: `cctao check`, `cctao baseline test` and `cctao rules` print one warning per
  such engine on stderr, such as
  `cctao: warning: ruff 0.18.0 is newer than cctao <version> was tested with (0.17); its findings may differ`
  (`is older than` for an older one, and `cannot read ruff's version` when the version cannot be read), and the
  engines line shows `ruff 0.18.0 (untested)`. The warning never changes the exit code.
- A rule is not available (exit 3) only when the installed version lacks a flag or feature the rule uses; the
  reason names it and the oldest version that has it.
- Releases before 1.1.0 refuse an older version, or one they cannot read, as not available (exit 3), and releases
  before 0.7.4 refuse a newer one too; with one of those, install the tested line (`pipx install "ruff==0.17.*"`).

**2. Check a tiny repository with one broken rule.** Paste the whole block into a macOS or Linux shell.
It creates a fresh temporary folder and prints its path. Keep this shell open for the next steps.

```sh
if tao_demo=$(mktemp -d /tmp/tao-demo.XXXXXXXX) && cd -P "$tao_demo" && git init -q; then
  tao_demo=$PWD
  printf 'Demo folder: %s\n' "$tao_demo"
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
  cctao check
else
  unset tao_demo
  printf '%s\n' 'Demo setup failed. Stop here.' >&2
  false
fi
```

On a successful setup, `cctao check` prints this and exits 1 (with your temporary path and ruff version):

```
app.py:2:17  error quality no-none-compare  owner web-team
  Comparison to `None` should be `cond is None`
  fix: Compare with `is None`.

engines: ruff 0.17.8
1 finding (1 error, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified
next: fix the findings above, or add an approved [[exception]] with its expires date to /tmp/tao-demo.A1b2C3d4/tao.toml
```

The finding says where, how severe, which kind, which rule and who owns the file; then ruff's own message; then the
fix from the rule file. The last line says what to do next. To fix it and record an approved exception, go on to
[First success in five minutes](#first-success-in-five-minutes).

By default, `cctao check` keeps local records in `~/.local/state/cctao`. This demo has no commit, so it writes
only to the savings log (`savings.jsonl`). `cctao state` shows the records, which are shared across repositories.
Leave them in place when you finish the demo.

**Measure it on your own repository:** give your agent [the test recipe](https://code-chi.ai/try). It works in a
scratch clone, never pushes, and reports measured bytes and time against the plain tools.

## What it needs and what it touches

- **Platforms.** macOS on Apple Silicon (arm64), Linux (x86_64 and arm64) and Windows (x64 and arm64). Intel Macs
  are not supported.
- **Required.** git: `cctao` finds the rule file at the top of a git repository. Each engine is optional: only the
  rules that name an engine need it, and a rule whose engine is missing is reported "not available" (exit 3), never
  clean. `cctao` installs no engine.
- **In the repository it checks,** `cctao check` writes nothing and never edits the code. An engine it runs keeps
  its own files as it does when you run it yourself, such as the build `cargo clippy` makes for a clippy rule.
  Two commands write there, and only when you run them: `cctao install --location local`, the skill file under
  `.claude`, `.codex` or `.grok` in the project; and `cctao import ruff`, which moves the project's ruff settings
  into the rule file ([A project that already has a lint config](#a-project-that-already-has-a-lint-config)).
- **Under your home folder,** `cctao check` appends to local records in `~/.local/state/cctao`:
  - `savings.jsonl`: one line for each check that ran an engine for a rule other than a `watch` rule: the time,
    the rule file's folder, the verb, two token counts and the session.
  - The local findings log, `telemetry/<root>.jsonl`, one file per repository: one line for each check that ends in
    a report, once the repository has a commit. It holds the run and each rule's result, with each finding's path,
    line and the engine's message.
  - `sessions/<session>.keys`: only when a session is set (`CCTAO_SESSION`). Each line is a rule, its engine and
    hashes of the files its run checked, so a run is counted once per session.

  `cctao check` never reads the logs back; it reads only its session's keys and `~/.config/cctao/config.toml`.
  `cctao state` shows the folder and what each file holds, and `cctao stats` sums the savings log. Each log is
  bounded at 16 MiB, with one older file kept. `cctao state off` stops every one of these writes.
- **Source files.** `cctao` parses none: it reads the engines' output and the rule file, and reads source only
  as bytes and lines, for the few cases under [What it is not](#what-it-is-not).
- **Other files.** `~/.config/cctao/config.toml` is written only by `cctao state off` and `cctao state on`.
  `cctao install`, which is optional, writes a skill file, `skills/cctao/SKILL.md`, in each harness folder you choose
  (`~/.claude`, `~/.codex` or `~/.grok`), copies the binary to `~/.local/bin/cctao` unless you pass `--no-place`, and
  records both in `~/.local/state/cctao/installed`. It changes no harness setting. `cctao import ruff` records each
  import in `~/.local/state/cctao/imports.jsonl`, so `--restore` can undo it. Some engine runs, and a `--base` run
  that runs rules on the base commit, use temporary files in the system's temporary folder and remove them after.
- **Network.** None. `cctao` has no network code, and its records never leave your machine. An engine is a program
  of its own: `cargo clippy` may download a crate's dependencies, as it does when you run it
  ([`SECURITY.md`](SECURITY.md)).

Every file, its lines and the switch: [`docs/reference/STATE.md`](docs/reference/STATE.md).

## Get it

`cctao` is one program, with no service and no account. Take it one of three ways.

**Version 1.2.0 has no download archives yet.** To use it now, build it from its tag (it needs git and a stable Rust
toolchain with cargo):

```
git clone --branch v1.2.0 https://github.com/codedaptive/tao
cd tao
cargo build --release --locked --bin cctao     # the binary: target/release/cctao
```

The curl, Homebrew and Windows installers below fetch the latest release, which is 1.1.1 until 1.2.0's archives
exist, so `cctao --version` after them prints 1.1.1.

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
cctao 1.2.0 (<commit>)
```

That is the version and the commit it was built from, its first 12 characters. Now go to [First run](#first-run), step 2.

### What each installer does

- **The curl installer** picks the release archive for your system, `cctao-<version>-<os>-<arch>.tar.gz` (`macos` or
  `linux`; `arm64`, or `x86_64` on Linux; it refuses an Intel Mac). It verifies the minisign signature on the release's `checksums.txt`, then the
  archive's SHA-256 sum against that file, and on macOS that the binary is signed by Codedaptive and that Gatekeeper
  accepts it. Then it puts the binary in `~/.cctao/bin` and links it into `~/.local/bin`. When `minisign` is not
  installed it fetches a pinned copy, minisign 0.12, checked against its SHA-256 sum; only when that fails does it
  stop and say how to install `minisign`. `CCTAO_VERSION=v1.2.0` installs a given release, and `CCTAO_INSTALL_DIR`
  and `CCTAO_BIN_DIR` choose the folders. It warns when another `cctao` earlier on your `PATH` would shadow the one
  it installed, and tells you how to put `~/.local/bin` on your `PATH` when it is not there. Run the command again
  to upgrade.
- **Homebrew** installs the same archive, checked against the SHA-256 sum in the formula.
- **The Windows installer** downloads `cctao-<version>-windows-x64.zip` (or `-windows-arm64.zip`) and makes the same
  signature and sum checks, fetching a pinned copy of `minisign` when you have none. It installs `cctao.exe` into
  `%LOCALAPPDATA%\cctao\bin` and adds that folder to your user PATH. `-ExecutionPolicy Bypass` applies to that one
  run and changes no system setting. `CCTAO_VERSION`, or `-Version v1.2.0`, installs a given release, and
  `CCTAO_INSTALL_DIR` chooses the folder.

The curl installer prints this (macOS on Apple silicon, with `minisign` installed; your home folder in place of
`/Users/you`, and the release's own time and commit):

```
Installing cctao v1.2.0 (macos-arm64)...
Signature and comment signature verified
Trusted comment: timestamp:<time>	file:checksums.txt	hashed
Installed  /Users/you/.cctao/bin/cctao
Linked     /Users/you/.local/bin/cctao
Quarantine attribute set on /Users/you/.cctao/bin/cctao (Gatekeeper will assess it on first run)

cctao 1.2.0 (<commit>)

Next, optionally: wire the cctao skill into your AI coding harnesses (Claude Code, Codex, Grok Build):
  cctao install --no-place
```

### Check a download yourself

Each release holds six archives, `checksums.txt`, its signature `checksums.txt.minisig`, and SLSA build provenance
for every file (an `.intoto.jsonl` file). To check one by hand:

```
V=v1.2.0
curl -fsSLO https://github.com/codedaptive/tao/releases/download/$V/cctao-$V-macos-arm64.tar.gz
curl -fsSLO https://github.com/codedaptive/tao/releases/download/$V/checksums.txt
curl -fsSLO https://github.com/codedaptive/tao/releases/download/$V/checksums.txt.minisig
minisign -Vm checksums.txt -P RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
shasum -a 256 --ignore-missing -c checksums.txt
```

```
Signature and comment signature verified
Trusted comment: timestamp:<time>	file:checksums.txt	hashed
cctao-v1.2.0-macos-arm64.tar.gz: OK
```

The key is the one in [`distribution/minisign.pub`](distribution/minisign.pub). On Linux,
`sha256sum --ignore-missing -c checksums.txt` checks the sum. On Windows, compare
`(Get-FileHash .\cctao-v1.2.0-windows-x64.zip -Algorithm SHA256).Hash` with the zip's line in `checksums.txt`. Each
archive holds the program (`cctao`, or `cctao.exe` in the two Windows zips), `LICENSE` and `README.md`: put the
program in a folder on your PATH.

### Wire it into an AI coding harness

This step is optional. It writes a skill file that tells Claude Code, Codex or Grok Build how to run `cctao` and read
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

- A harness is found when its folder is in your home: `~/.claude`, `~/.codex` or `~/.grok`. One you name that is
  not found is not wired, and install says so.
- `--target claude,codex,grok` names the harnesses, and `-y` takes every one it found.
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
stay in `~/.local/state/cctao` ([What cctao keeps](docs/reference/STATE.md)); delete that folder to remove them.

## First success in five minutes

Continue in the same shell and temporary folder as [First run](#first-run). The edits below check that you're
still in that folder. If you changed folders, closed the shell or setup failed, start again at First run, step 2.
Before editing, check that `cctao rules` shows the rule file under the printed demo path:

```
$ cctao rules
rule file: /tmp/tao-demo.A1b2C3d4/tao.toml
rules (1):
  no-none-compare  ruff  quality  error  paths: all files  available
not applicable (0):
exceptions in force (0):
exceptions expired (0):
approvals: not checked (no [approvals])
next: nothing to do
```

`available` says ruff was found at a version `cctao` runs.

**1. Fix it.**

```sh
[ -n "${tao_demo:-}" ] && [ "$PWD" = "$tao_demo" ] && cat > app.py <<'EOF'
def is_missing(x):
    return x is None
EOF
```

```
$ cctao check
engines: ruff 0.17.8
0 findings (0 errors, 0 warnings; 0 security), 0 silenced, 0 exceptions in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified
next: nothing to do
$ echo $?
0
```

**2. Record an exception.** An old file breaks the same rule, and the team agrees to leave it until it is
replaced:

```sh
[ -n "${tao_demo:-}" ] && [ "$PWD" = "$tao_demo" ] && cat > legacy.py <<'EOF'
def is_unset(value):
    return value == None
EOF
```

`cctao check` now reports `legacy.py:2:21` and exits 1. Write the approval into the rule file, with who approved
it and its last day:

```sh
[ -n "${tao_demo:-}" ] && [ "$PWD" = "$tao_demo" ] && cat >> tao.toml <<'EOF'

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
engines: ruff 0.17.8
0 findings (0 errors, 0 warnings; 0 security), 1 silenced, 1 exception in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified
next: nothing to do
$ echo $?
0
```

The finding is silenced, and the report counts it: `1 silenced, 1 exception in force`. `cctao rules` lists the
exception with its approver and reason:

```
exceptions in force (1):
  no-none-compare  legacy.py  approved: Sam Lee  reason: legacy.py is replaced in the spring release
```

From 2027-07-01 the exception silences nothing: the finding is reported again, and the report lists the exception
as expired. `approved` is shown as you wrote it. Add an `[approvals]` table and `cctao check --base <rev>` checks who
approved each exception a change brings ([Approvals](docs/reference/RULE_FILE.md#approvals-approvals)).
`cctao check --json` prints the same report as one JSON object for a program.

When you're finished, leave the demo folder. If you want to clean up, remove only the temporary folder whose
path you printed in First run.

### Now your own repository

Open a shell at the root of your repository. **If `tao.toml` already exists, keep it** and skip straight to the
checks, including on repeat runs. If it's absent, use your editor to create a new `tao.toml` with these two lines
for 53 starter rules. If prompted to overwrite a file, cancel.

```toml
version = 1
baseline = ["standard@1"]
```

Run the checks from that same root:

```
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

`cctao` carries seven set versions: `standard@1`, `@2` and `@3`, `house@1` and `@2`, and `comments@1` and `@2`.
`standard@2` and `standard@3` are `standard@1` plus ten rules at severity `error` that report a comment a change
adds; `comments@1` and `comments@2` are those ten alone. A released set never changes, so a newer version is a new
entry you move to ([Baseline sets](docs/reference/RULE_FILE.md#baseline-sets)).

### A project that already has a lint config

Take a Python project whose `pyproject.toml` already sets up ruff:

```toml
[tool.ruff]
line-length = 100
exclude = ["vendor"]

[tool.ruff.lint]
select = ["E", "F"]
ignore = ["E501"]

[tool.ruff.lint.per-file-ignores]
"legacy.py" = ["E711"]
```

`cctao` reads that settings file for every ruff rule. It looks from the rule file's folder up to the top of the
repository for the first `.ruff.toml`, `ruff.toml`, or `pyproject.toml` with a `[tool.ruff]` table, runs ruff with
it, adds the rule's `check` to the codes the project selects, and keeps the project's `ignore` and
`per-file-ignores`. The codes the project selects that no rule of yours names are reported too, under the rule
`ruff-project` at severity `warning`. Take the first run's rule file with `owner = "py-team"`, an `app.py` with an
unused `import os`, an `x == None` and a line over 100 characters, and `x == None` in `legacy.py` and in
`vendor/v.py`. With ruff 0.17.8, `cctao check` exits 1 with:

```
app.py:1:8  warning quality ruff-project  owner py-team
  `os` imported but unused
  fix: Follow ruff's advice for F401, or turn it off in tao.toml.

app.py:4:17  error quality no-none-compare  owner py-team
  Comparison to `None` should be `cond is None`
  fix: Compare with `is None`.

engines: ruff 0.17.8
2 findings (1 error, 1 warning; 0 security), 1 silenced, 1 exception in force, 0 not available, 0 failed, 0 not applicable, 0 covers nothing, 0 expired, 0 unverified
```

- **Read from your settings:** `line-length` and `ignore` (no `E501` for the long line), `exclude` (nothing in
  `vendor`) and `per-file-ignores` (`legacy.py`'s `E711` is silenced, and the counts line says so).
- **Your selection:** `F401` comes from the project's `select`, under `ruff-project`. `cctao rules` lists that
  rule with `(from the project's ruff settings)` after it.
- **Who wins:** `settings_win = "project"`, the default, lets the project's ignores hold for your rules too.
  `settings_win = "tao"` at the top of the rule file runs your rules on a copy of the settings without them, so
  only the rule file's own `ignore` and `per_file_ignores` params apply
  ([`ENGINES.md`](docs/reference/ENGINES.md#ruff)).

To keep every ruff setting in the rule file instead, `cctao import ruff` moves them there: one rule per selector
(here `ruff-e` and `ruff-f`, at severity `warning`), the project's ignores as each rule's `ignore` and
`per_file_ignores` params, and the other settings into `tao-ruff.toml` beside the rule file. The old `ruff.toml` or
`.ruff.toml` is renamed to `<name>.old`, or the `[tool.ruff]` tables are cut from `pyproject.toml` into
`pyproject.toml.ruff.old`. `--dry-run` prints what it would do and changes nothing; `--restore` puts the settings
back, and `cctao uninstall` restores every import first.

A `# noqa` comment still hides a finding before `cctao` sees it. `standard@1`'s `tm-python-suppression` rule
reports each `noqa` comment.

## When it fails

Every failure `cctao` reports ends with a `next:` line. Do what it says and run the command again. These are the
ones a newcomer meets:

| You see | It means | Do this |
|---|---|---|
| `cctao: command not found` | `~/.local/bin` is not on your PATH | `export PATH="$HOME/.local/bin:$PATH"`, then `cctao --version` |
| `cctao: minisign is needed to check the release signature; it was not found and could not be fetched.` | The curl installer checks the release's signature with `minisign`. None was installed, and its pinned copy could not be downloaded or did not match its sum | `brew install minisign` or `apt-get install minisign` (the message lists more), then run the installer again |
| `cctao: could not resolve the latest version; set CCTAO_VERSION` | The installer could not ask GitHub for the newest release | `curl -fsSL https://raw.githubusercontent.com/codedaptive/tao/main/install.sh \| CCTAO_VERSION=v1.2.0 sh` |
| Exit 2, `cctao: not in a git repository: <folder>` | `cctao` finds the rule file at the top of a git repository | `cd` into the repository, or `git init`; then `cctao rules` |
| Exit 2, `cctao: no rule file at <folder>/tao.toml` | The repository has no rule file yet | Write `tao.toml` at the top of the repository ([First run](#first-run)); then `cctao rules` |
| Exit 2, a line such as ``<file>:10:1  [[exception]] is missing `expires` `` | The rule file has a problem, at that line and column. Nothing was checked | Fix each line listed; `cctao rules` reads the file again without running an engine |
| Exit 3, `not available: <rule> (ruff): ruff not found on PATH` | The rule's engine is not installed. The code was not fully checked | Install the engine the `next:` line names; `cctao rules` then shows the rule as `available` |
| Exit 3, `<engine> <version> lacks <flag or feature>, which cctao uses for this rule; install <engine> <oldest version> or later` | The installed engine is older than a flag or feature the rule needs. The code was not fully checked | Install that version of the engine or a later one ([the list](docs/reference/ENGINES.md#what-holds-for-every-engine)); then `cctao rules` |
| On stderr, `cctao: warning: ruff 0.18.0 is newer than cctao <version> was tested with (0.17); its findings may differ` (or `is older than`, or `cannot read ruff's version`) | The engine is at a version in none of the lines this `cctao` was tested with, or its version could not be read. It ran, the check counts, and the engines line shows ` (untested)` after its version | Nothing is needed. To match the tested results, `pipx install "ruff==0.17.*"` |
| Exit 1, with findings | A quality rule at severity `error` was broken | Fix each finding as its `fix:` line says, or record an approved exception; then `cctao check` |
| Exit 5, a line starting `failed: <rule> (<engine>)` | The rule gave no answer: its `check` or `params` were refused, or the engine failed | Read the reason under `stderr of <rule> (<engine>):`, correct the rule, then `cctao check` |
| Exit 6, `covers nothing: <rule> (<engine>)` | The rule's `paths` match no file, so it checks nothing | Fix the rule's `paths` or remove the rule; then `cctao check` |
| Exit 4, with findings | The only errors are security findings. They never refuse | Raise each with its owner; work goes on |

Exit 3 and exit 5 are never a pass: some rule did not run. `cctao help` prints every command and every exit code,
and [`OUTPUT.md`](docs/reference/OUTPUT.md#exit-codes) has the order they win in.

## Why try it

A repository's rules are scattered: the lints it turned on, the house rules no stock linter can state, the
exceptions somebody agreed to. Tao puts them in one file and answers with one report.

- **One file holds the agreement.** Each rule names the engine that checks it, where it applies, and the fix text
  shown when it is broken. Each approved exception is a dated table in the same file, never a comment in the code,
  and every report counts them.
- **One report, whichever engine found it.** Text for a person or JSON for a program, a fixed exit code, and a last
  line that says what to do next. 29 engines answer in the same shape.
- **A check that did not run is never a pass.** A missing engine, or one too old for a flag the rule needs, is
  `not available` (exit 3), a `check` that cannot be read is `failed` (exit 5), and a rule that covers no file
  `covers nothing` (exit 6).
- **A new rule does not wait for old code.** `--base <rev>` reports only what the change since that commit caused.
- **It is proven on the real engines.** `cctao baseline test` runs the 274 rules of the seven set versions built
  into `cctao`, each on a file that breaks it and a file that does not, in throwaway repositories. It ends with a
  counts line, `274 rules: <n> hold, <n> broken, <n> not available, <n> not applicable`; a rule whose engine is
  missing is counted not available, never as holding. Run it yourself, with ast-grep, ruff, clippy, SwiftLint and
  git installed: it reads no rule file and checks nothing of yours. `make accept` runs the acceptance checks, the
  built binary against each of the 29 engines for real, and writes the report to `target/accept-report.md`.

For an AI agent the report is also less to read. Measured once for this page, in the First run's repository (one
ruff 0.17.4 run of rule `E711` on `app.py`), `CCTAO_TOKENS_SAVED=1 cctao check` opened with:

```
[cctao] tokens saved ≈ 82 (40%) — this output ≈ 123 tok vs the raw output of 1 engine run(s) ≈ 205 tok (estimate)
```

Tokens are characters / 4, rounded half up: ruff printed 818 characters of JSON, and `cctao`'s whole answer was 123
tokens. Both hold the repository's path, 65 characters long in that run, so the numbers move with your folder.
`cctao check` keeps that estimate for every check, and `cctao stats` adds it up
([Tokens saved](docs/reference/OUTPUT.md#tokens-saved)).

## Who it is for

- **A person or an AI coding agent working in a git repository** who wants one command that answers "does this
  code meet the rules here, and if not, what do I change?"
- **A team with house rules** that a stock linter cannot say ("no stored Bool on a persisted type", "only this
  folder may start git"), written once as ast-grep rules and checked beside the stock lints.
- **A team turning a rule on in old code:** `--base <rev>` reports only what the change since that commit caused:
  rules with findings are run again on that commit and the findings it already had are left out, so a rule can stop
  new cases before the old ones are cleaned up. Add `--added-lines` to report only findings on lines added since
  then, without running the base.
- **A script or CI step that decides what blocks:** the exit code says what kind of result it was, and security
  findings have their own code that never refuses.

## What it is not

- **Not a linter and not a parser.** Tao parses no source code: every rule names an engine that does the reading, and
  `cctao` reads the engine's output and the rule file. It reads a source file itself only as bytes and lines, never as
  code: the `#!` line of a file with no extension or a shell extension, for a ShellCheck rule; with `--base`, the text of each finding's
  line, now and at the base commit, to match a finding across the change; an untracked file's lines, for a git rule or
  an ast-grep rule in count mode, to count them; and with a session set (`CCTAO_SESSION`), a hash of each file a run
  checked. A rule that has files to check and no engine to check them is reported "not available", or "failed" when its
  `check` or `params` were refused, never clean.
- **Not a fixer or a formatter.** It never edits the code it checks. There is no `--fix`.
- **Not a gate by itself.** It reports and sets an exit code. A CI step or a hook that runs it on every change
  decides what a finding blocks.
- **Not a service.** No daemon, no background process, no network code. It does keep local records on your own
  disk, listed under [What it needs and what it touches](#what-it-needs-and-what-it-touches); `cctao check` appends
  to them, and the one it reads back is its session's keys.
- **Not an installer for the engines.** You install clippy, SwiftLint, ruff, ast-grep and the others yourself;
  [`ENGINES.md`](docs/reference/ENGINES.md#the-engines-at-a-glance) lists the program each one needs.

## The rule file

`tao.toml`, at the top of the repository, holds every rule and every exception:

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

A rule names its engine, what the engine is asked (`check`), the files it covers, its severity (`error`, `warning`
or `watch`) and the fix shown with each finding. An exception names one rule and one file, who approved it and its
last day. `baseline = ["standard@1"]` adds a set of rules built into `cctao`. A rule file with a problem is never
half-used: `cctao` lists every problem as `file:line:col  what  fix`, runs nothing, and exits 2.

Every key, the baseline sets, the glob rules and every problem `cctao` reports:
[`docs/reference/RULE_FILE.md`](docs/reference/RULE_FILE.md).

## Engines

`cctao` runs 29 engines: clippy, SwiftLint, ruff, ast-grep, ShellCheck, git, pylint, clang-tidy, golangci-lint,
gitleaks, cargo-audit, vulture, Periphery, ESLint, mypy, PMD, detekt, RuboCop, PHPStan, dart, actionlint, sqlfluff,
hadolint, yamllint, Vale, stylelint, markdownlint-cli2, cargo (for cargo-metadata) and Swift (for swift-package). Each
runs as a program, at a version in its tested line or, untested, at any other ([First run](#first-run) has the policy). Tao
links no engine and takes its findings only from what the engine prints; the report shows the rule's own `severity` and
`fix`.

Tessera is now Code Chi Ting (`ccting`). A rule naming `engine = "ting"` is accepted and reported not available.
`tessera`, its old name, is an unknown engine: a rule file that names it is refused (exit 2). `cctao` does not run
Ting yet.

What each engine runs, the program it needs, its tested line, and when its rule is "not available" or "failed":
[`docs/reference/ENGINES.md`](docs/reference/ENGINES.md).

## Reference

| Page | What it answers |
|---|---|
| [`COMMANDS.md`](docs/reference/COMMANDS.md) | Every command and every flag of `cctao check` |
| [`RULE_FILE.md`](docs/reference/RULE_FILE.md) | Every key of `tao.toml`, the baseline sets and exceptions |
| [`OUTPUT.md`](docs/reference/OUTPUT.md) | The text and JSON reports, the exit codes and the order they win in, tokens saved, the telemetry line |
| [`ENGINES.md`](docs/reference/ENGINES.md) | What is run for each engine, its tested line, "not available" and "failed" |
| [`STATE.md`](docs/reference/STATE.md) | What `cctao` keeps on your disk, its bound, and the switch that turns it off |

## How it fits Code Chi

[Code Chi](https://code-chi.ai) is a family of small command-line tools for people and AI coding agents who work in one
repository. Each is its own program and does one job. Xiu needs Ting, and Dan needs Wuji; Tao needs none of the
others. Tao is the one that checks code against rules.

| Tool | Program | What it does |
|---|---|---|
| [Code Chi Ting](https://github.com/codedaptive/ting) | `ccting` | Reads the code and graphs it |
| **Code Chi Tao** | `cctao` | Checks code against the rules a repository chose |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Skips tests that already passed on the same inputs, with a receipt for each run |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | `ccwuji` | Keeps agents apart and lands their work in plain git |
| [Code Chi Xiu](https://github.com/codedaptive/xiu) | `ccxiu` | Edits code across files, checked before it writes |
| [Code Chi Dan](https://github.com/codedaptive/dan) | `codeteam2` (ccdan is coming) | Runs a standing team of agents |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | a Rust library | The git library |
| [MOOT](https://github.com/codedaptive/mootx01-ce) | `mootx01` | The memory layer for coding agents |

Works with [MOOT](https://github.com/codedaptive/mootx01-ce).

What Tao takes from the others:

- **`ccvcslib`.** Tao is built with it: every question `cctao` asks git about a repository goes through that
  library, pinned by tag in `Cargo.toml`.
- **Code Chi Ting.** A rule file may name `ting` as an engine (its old name `tessera` is an unknown engine); those
  rules are accepted and reported "not available", since `cctao` does not run Ting yet. Nothing else in Tao needs Ting.
- **Dan, Jin, Wuji and Xiu.** Tao needs nothing from them and never runs them.

With none of them installed, `cctao` checks a plain git repository. Its settings outside the rule file are the savings
switch and the recording switch, both in `~/.config/cctao/config.toml`. Its public environment variables are: `HOME`,
which places that file, the savings log, the session keys and the telemetry file; `CCTAO_TOKENS_SAVED`, which turns the
tokens-saved line on or off; and `CCTAO_SESSION`, which names the session a tokens-saved count belongs to (see [Tokens
saved](docs/reference/OUTPUT.md#tokens-saved)). It finds git and the engines on `PATH` (ESLint first in the rule file's
folder's `node_modules/.bin`).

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
| `crates/procio` | Starts the programs Tao runs. The git questions of `cctao check` and `cctao rules` go through the `ccvcslib` library, from `engines`, `report` and `cli` |
| `crates/ports` | The interfaces to the outside: running a program, asking git, files and the clock, and their plain types |
| `crates/ports-fakes` | A stand-in for each of those interfaces, for tests, and the contract tests every implementation passes |
| `crates/host` | Files and the clock, for real: temporary paths, and opening a file without following a link |
| `crates/repo-git` | The git interface, answered by the `ccvcslib` library |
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

- **Version:** 1.2.0, the one `cctao --version` prints, tagged `v1.2.0` with no download archives yet: build it from
  the tag ([Get it](#get-it)); the installers fetch 1.1.1, the latest release. See [`CHANGELOG.md`](CHANGELOG.md).
- **Proven:** the acceptance checks (`make accept`) run the built binary against every engine `cctao` runs, each
  real: clippy, SwiftLint, ruff, ast-grep, ShellCheck, git, golangci-lint, pylint, clang-tidy, vulture, Periphery,
  gitleaks, cargo-audit, ESLint, mypy, PMD, detekt, RuboCop, PHPStan, dart, actionlint, sqlfluff, hadolint,
  yamllint, Vale, stylelint, markdownlint-cli2, cargo (for cargo-metadata) and Swift (for swift-package). They cover
  a stock lint in Rust, Swift and Python, new findings only against a base commit in both compare modes, a house
  rule in Swift and Rust, an absent engine, an exception, a run with nothing but `PATH` and `HOME` set, a security
  rule, a rule that a command is named only inside one kit, clippy's `warnings` with an `allow` list, and, for each
  of the other 25 engines, a finding that is reported with its rule, place and fix, and a rule that is not
  available when the engine is off `PATH`. They also run `cctao baseline test`, whose 274 rules (`comments@1` and
  `@2`, 10 each; `house@1` and `@2`, 36 and 39; `standard@1`, `@2` and `@3`, 53, 63 and 63) must hold on their own
  failing and passing cases. The tested version of each engine is in
  [`docs/reference/ENGINES.md`](docs/reference/ENGINES.md#what-holds-for-every-engine).
- **Platforms:** macOS on Apple Silicon (arm64), Linux (x86_64 and arm64) and Windows (x64 and arm64).
- **Not available today:** rules with `engine = "ting"`, for Code Chi Ting, which `cctao` does not run yet (see
  [Engines](#engines)).
- **License:** MIT; see [`LICENSE`](LICENSE).

---

*Tao is a [Codedaptive](https://codedaptive.com) project.*
