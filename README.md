![Code Chi Tao. Same rules for every agent.](docs/assets/tao-hero.png)

# Code Chi Tao

**See which rules your change breaks and how to fix each violation.**

Code Chi Tao (`cctao`) reads your team's rules from `tao.toml`, runs checkers such as Ruff, Clippy and
SwiftLint, and combines their findings into one report. Each finding includes the fix your team wrote for
that rule. Tao doesn't edit the code it checks.

Use `cctao check` for the whole repository. Reviewing a branch? `cctao check --base main` leaves out
findings that were already on `main`.

[First run](#first-run) · [Your repository](#your-repository) · [Reference](#reference) · [Releases](https://github.com/codedaptive/tao/releases) · [Code Chi tools](#how-it-fits-code-chi)

## First run

This example catches a Python comparison with `None`. You'll see the line that broke the rule, fix it and
run the same check again. You need Git and Ruff on your `PATH`. Tao doesn't install engines.

### Install Tao

With Homebrew on an Apple Silicon Mac or Linux:

```sh
brew install codedaptive/codechi/cctao
cctao --version
```

For other setups, including Intel Macs and Windows, see [Get it](#get-it). The example below uses a macOS
or Linux shell.

### Catch a mistake

Paste this block as a unit. It creates a fresh temporary Git repository and prints its path. Keep the shell
open in that folder. If setup fails, stop here.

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

The check exits **1**. Here's the finding from the report:

```text
app.py:2:17  error quality no-none-compare  owner web-team
  Comparison to `None` should be `cond is None`
  fix: Compare with `is None`.
```

Ruff caught `== None` on line 2. The rule in `tao.toml` supplies the name `no-none-compare` and the fix.
If you see `not available` instead, check that `ruff --version` works in this shell. A missing engine
isn't a clean result.

### Fix it and check again

In the same shell, run `cctao rules` and check that the rule file is in the printed demo folder. This block
replaces only the demo's `app.py`. If you left that folder or closed the shell, start again at
[Catch a mistake](#catch-a-mistake).

```sh
if [ -n "${tao_demo:-}" ] && [ "$PWD" = "$tao_demo" ]; then
  cat > app.py <<'EOF'
def is_missing(x):
    return x is None
EOF
  cctao check
else
  printf '%s\n' 'Not in the demo folder. Stop here.' >&2
  false
fi
```

The same rule now passes. The report shows **0 findings**, ends with `next: nothing to do` and exits **0**.

Leave the demo folder when you're done. To clean up, remove only the temporary folder whose path you printed.
Keep Tao's [local records](docs/reference/STATE.md) in place: they cover other repositories too.

## Your repository

Start at the root of a Git repository you trust. Tao runs programs with your permissions. Review the rule file
and the [security guidance](SECURITY.md) before checking an unfamiliar project.

**If `tao.toml` exists, keep it.** On repeat runs, go straight to the commands below. If the file is absent,
use your editor to create it with a [built-in rule set](docs/reference/RULE_FILE.md#baseline-sets). Cancel if
asked to overwrite anything.

```toml
version = 1
baseline = ["standard@1"]
```

| To answer this question | Run |
|---|---|
| Which rules apply, and are their engines available? | `cctao rules` |
| What does the whole repository report? | `cctao check` |
| What did my change introduce compared with `main`? | `cctao check --base main` |
| What did I add on new lines only? | `cctao check --base main --added-lines` |
| Did this change weaken a rule or add an exception? | `cctao rules --loosened --base main` |
| How can a script read the report? | `cctao check --json` |

Use your own base branch, tag or commit in place of `main`. A change can cause a finding on a line you didn't
edit. Use `--base` to catch that case; add `--added-lines` only when you want to limit the report to added lines.

### Engines

Tao runs each engine as a separate program. Install the ones your rules need. The [engine reference](docs/reference/ENGINES.md)
lists the programs, the checks they support and how Tao reports a missing or failed engine.

## Get it

**Signed releases.** Codedaptive signs Tao's macOS binaries with Apple Developer ID and its Windows binaries
with Microsoft Authenticode. Apple also notarizes the macOS binaries. On macOS, Windows and Linux, you can
verify the Minisign signature on `checksums.txt` with [Codedaptive's public key](distribution/minisign.pub),
then compare your download's SHA-256 hash with the signed list.

Choose a [release archive](https://github.com/codedaptive/tao/releases) for your operating system and processor,
or review the installer for [macOS and Linux](install.sh) or [Windows](install.ps1). For a manual install,
verify the archive before unpacking it, then put `cctao` (`cctao.exe` on Windows) on your `PATH`.
Run `cctao --version` to see the version and commit. See the [changelog](CHANGELOG.md) for release details.

### Check a download yourself

In a new, empty folder, save the archive, `checksums.txt` and `checksums.txt.minisig` from the same release.
Save the project's [public key](distribution/minisign.pub) as `minisign.pub`. In that folder, use Minisign
to verify the checksum file before trusting any hash in it:

```sh
minisign -Vm checksums.txt -p minisign.pub
```

Stop if the signature fails. Check the archive with `shasum -a 256 --ignore-missing -c checksums.txt` on
macOS or `sha256sum --ignore-missing -c checksums.txt` on Linux. Look for your archive's name followed by
`OK`. On Windows, compare the SHA-256 value from PowerShell's `Get-FileHash` with the entry for that exact
filename. Don't use an archive with a missing or mismatched hash.

### Wire it into an AI coding harness

This is optional. Run `cctao install --no-place` to choose a harness and install its skill without copying the
binary. See [AI setup](AI_START_HERE.md) and the [documentation index for agents](llms.txt).

## Reference

| Question | Where to look |
|---|---|
| Which commands and flags can I use? | [Commands](docs/reference/COMMANDS.md) |
| How do I scope a rule, set an owner or approve an exception? | [Rule file](docs/reference/RULE_FILE.md) |
| What do the exit codes and JSON fields mean? | [Output](docs/reference/OUTPUT.md) |
| Which checkers can I use with my project? | [Engines](docs/reference/ENGINES.md) |
| What does Tao store locally, and how can I turn recording off? | [Local state](docs/reference/STATE.md) |

## How it fits Code Chi

Tao works on its own. You don't need any other [Code Chi](https://code-chi.ai) tool to check a repository.

| Tool | Program | What it does |
|---|---|---|
| [Code Chi Ting](https://github.com/codedaptive/ting) | `ccting` | Reads the code and graphs it |
| **Code Chi Tao** | `cctao` | Checks code against the rules a repository chose |
| [Code Chi Jin](https://github.com/codedaptive/jin) | `ccjin` | Skips tests that already passed on the same inputs, with a receipt for each run |
| [Code Chi Wuji](https://github.com/codedaptive/wuji) | `ccwuji` | Keeps agents apart and lands their work in plain git |
| [Code Chi Xiu](https://github.com/codedaptive/xiu) | `ccxiu` | Edits code across files, checked before it writes |
| [Code Chi Dan](https://github.com/codedaptive/dan) | `codeteam2` | Runs a standing team of agents |
| [ccvcslib](https://github.com/codedaptive/ccvcslib) | a Rust library | The git library |

## Contributing

See [Contributing](CONTRIBUTING.md) for build instructions and how to add an engine. Report vulnerabilities
through [Security](SECURITY.md). Code Chi Tao is a [Codedaptive](https://codedaptive.com) project licensed
under the [MIT License](LICENSE).
